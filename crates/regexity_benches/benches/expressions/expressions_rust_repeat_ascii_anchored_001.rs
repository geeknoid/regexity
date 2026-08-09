//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_repeat_ascii_anchored_001";
regexity::regex!(Native0, "^MAIL_EWS_([A-Z0-9_]+)_USER$", dialect = Rust);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "^MAIL_OAUTH2_([A-Z0-9_]+)_PROVIDER$",
    dialect = Rust
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Native2, "^http://localhost:([0-9]{4})$", dialect = Rust);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "^m\\/44'\\/637'\\/[0-9]+'\\/[0-9]+'\\/[0-9]+'?$",
    dialect = Rust
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "^/\\*+!?", dialect = Rust);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, "^--\\[=*\\[", dialect = Rust);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "^data:application\\/json;(?:charset=utf-8;)?base64",
    dialect = Rust
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "^https?://(?:www\\.)?[-a-zA-Z0-9@:%._\\+~#=]{1,256}\\.[a-zA-Z0-9()]{1,6}\\b(?:[-a-zA-Z0-9()@:%_\\+.~#?&//=]*)$",
    dialect = Rust
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Native8, "(?i)\\bwarn(?:ing)?\\b", dialect = Rust);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native9, "(?i)\\bhand-?off\\b", dialect = Rust);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    "\\b[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\\.[A-Z|a-z]{2,}\\b",
    dialect = Rust
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "\\b[A-Za-z0-9_\\-]{40,}\\.[A-Za-z0-9_\\-]{6,}\\.[A-Za-z0-9_\\-]{6,}\\b",
    dialect = Rust
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native12,
    "\\b[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\\.[A-Za-z]{2,}\\b",
    dialect = Rust
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "\\b[0-9a-fA-F]{8}\\b-[0-9a-fA-F]{4}\\b-[0-9a-fA-F]{4}\\b-[0-9a-fA-F]{4}\\b-[0-9a-fA-F]{12}\\b",
    dialect = Rust
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "(?i)\\b[0-9a-f]{4}:[0-9a-f]{2}:[0-9a-f]{2}\\.[0-7]\\b",
    dialect = Rust
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Native15, "(?m)\\b-?[0-9][0-9._]*\\b", dialect = Rust);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Native16, "\\blevel=([A-Za-z]+)", dialect = Rust);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Native17, "\\b1(s?)\\b", dialect = Rust);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Native18, "\\bsk-proj-[A-Za-z0-9_-]+\\b", dialect = Rust);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Native19, "\\bBV[0-9A-Za-z]+\\b", dialect = Rust);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Native20, "\\brun-[0-9a-fA-F-]{36}\\b", dialect = Rust);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Native21, "[ \\t]+$", dialect = Rust);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Native22, "\\?+$", dialect = Rust);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Native23, "\\*+/$", dialect = Rust);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Native24, "\\.[A-Za-z0-9]{2,}$", dialect = Rust);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Native25, "\\]=*\\]$", dialect = Rust);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
static ENTRIES: [support::Entry; 26usize] = [
    support::Entry {
        local: 0usize,
        index: 14736usize,
        id: "b011d151a31c7f0c",
        pattern: "^MAIL_EWS_([A-Z0-9_]+)_USER$",
        engine: "Rust regex",
        url: "https://github.com/tecnologicachile/mail-mcp/blob/26827b5f2f61ebbfb5bfe0eeeb039ede39b13ea4/src/config.rs#L420",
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
        index: 14734usize,
        id: "f1dcfb47d1103b9e",
        pattern: "^MAIL_OAUTH2_([A-Z0-9_]+)_PROVIDER$",
        engine: "Rust regex",
        url: "https://github.com/tecnologicachile/mail-mcp/blob/26827b5f2f61ebbfb5bfe0eeeb039ede39b13ea4/src/config.rs#L321",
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
        index: 14215usize,
        id: "baeab4183477ac41",
        pattern: "^http://localhost:([0-9]{4})$",
        engine: "Rust regex",
        url: "https://github.com/dani-garcia/vaultwarden/blob/fa2566d14fc745937ce104011475eca9e6c7a6f6/src/sso.rs#L200",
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
        index: 14596usize,
        id: "2f236e8247114f8a",
        pattern: "^m\\/44'\\/637'\\/[0-9]+'\\/[0-9]+'\\/[0-9]+'?$",
        engine: "Rust regex",
        url: "https://github.com/tacogips/aptos-atomic-arb-bot/blob/7c7489d76cfa16e062d0b3d0fa32e219cb83d0de/keyless/pepper/common/src/vuf/slip_10.rs#L59",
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
        index: 14105usize,
        id: "cabb9359518f0b25",
        pattern: "^/\\*+!?",
        engine: "Rust regex",
        url: "https://github.com/colbymchenry/codegraph/blob/6a056ec5db35172f9dc348f87b54ea415aa5169e/codegraph-kernel/src/docstring.rs#L47",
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
        index: 14107usize,
        id: "5ed5f46e0d22ace8",
        pattern: "^--\\[=*\\[",
        engine: "Rust regex",
        url: "https://github.com/colbymchenry/codegraph/blob/6a056ec5db35172f9dc348f87b54ea415aa5169e/codegraph-kernel/src/docstring.rs#L49",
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
        index: 14022usize,
        id: "bda0328ca553d331",
        pattern: "^data:application\\/json;(?:charset=utf-8;)?base64",
        engine: "Rust regex",
        url: "https://github.com/vercel/next.js/blob/7421a868ad7eb878efcaa27cbc280b39e72ed757/turbopack/crates/turbopack-ecmascript/src/source_map.rs#L98",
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
        index: 14509usize,
        id: "7b02c71315f872f1",
        pattern: "^https?://(?:www\\.)?[-a-zA-Z0-9@:%._\\+~#=]{1,256}\\.[a-zA-Z0-9()]{1,6}\\b(?:[-a-zA-Z0-9()@:%_\\+.~#?&//=]*)$",
        engine: "Rust regex",
        url: "https://github.com/0PandaDEV/Qopy/blob/81a56af57f7ec6b74df1e376bbb199c70d454930/src-tauri/src/api/clipboard.rs#L155",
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
        index: 14046usize,
        id: "46438c1a50e6de25",
        pattern: "(?i)\\bwarn(?:ing)?\\b",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/python/uv_cmd.rs#L32",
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
        index: 14709usize,
        id: "f992e7048ec926d8",
        pattern: "(?i)\\bhand-?off\\b",
        engine: "Rust regex",
        url: "https://github.com/fluree/db/blob/54ab2f7c1b071f02aafdbeb660318f1859617a97/fluree-db-memory/src/audit.rs#L356",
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
        index: 14127usize,
        id: "40073a3f298728b4",
        pattern: "\\b[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\\.[A-Z|a-z]{2,}\\b",
        engine: "Rust regex",
        url: "https://github.com/memvid/memvid/blob/e6bd9f7b9c38cd8d5370fa0fc936ac1dcd751813/src/pii.rs#L85",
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
        index: 14132usize,
        id: "c6f3715c46ac0049",
        pattern: "\\b[A-Za-z0-9_\\-]{40,}\\.[A-Za-z0-9_\\-]{6,}\\.[A-Za-z0-9_\\-]{6,}\\b",
        engine: "Rust regex",
        url: "https://github.com/memvid/memvid/blob/e6bd9f7b9c38cd8d5370fa0fc936ac1dcd751813/src/pii.rs#L135",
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
        index: 14104usize,
        id: "e129f6dc3a0dca46",
        pattern: "\\b[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\\.[A-Za-z]{2,}\\b",
        engine: "Rust regex",
        url: "https://github.com/unslothai/unsloth/blob/e1653bcd1da874466da48ee5360ff60fc10d7973/studio/src-tauri/src/diagnostics/redaction.rs#L181",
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
        index: 7823usize,
        id: "9f92c47b5fd9a696",
        pattern: "\\b[0-9a-fA-F]{8}\\b-[0-9a-fA-F]{4}\\b-[0-9a-fA-F]{4}\\b-[0-9a-fA-F]{4}\\b-[0-9a-fA-F]{12}\\b",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/pipeline/src/etl/processor/digest.rs#L84",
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
        index: 14716usize,
        id: "a43f289be6c01816",
        pattern: "(?i)\\b[0-9a-f]{4}:[0-9a-f]{2}:[0-9a-f]{2}\\.[0-7]\\b",
        engine: "Rust regex",
        url: "https://github.com/kata-containers/kata-containers/blob/894e1956bb340752b30f7ad49879972234a0098c/src/runtime-rs/crates/hypervisor/src/device/driver/vfio_device/core.rs#L795",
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
        index: 1651usize,
        id: "b151824ae6bba17b",
        pattern: "(?m)\\b-?[0-9][0-9._]*\\b",
        engine: "Rust regex",
        url: "https://github.com/medialab/xan/blob/60a89e5e2644400dec0f227f0d75ef3962ef92ed/src/cmd/help.rs#L608",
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
        index: 14801usize,
        id: "0f5cc9aaab9f03de",
        pattern: "\\blevel=([A-Za-z]+)",
        engine: "Rust regex",
        url: "https://github.com/dinglebear-ai/cortex/blob/63df9d6223d51db93a17ce05f6d1d32ef73b3066/src/receiver/enrichment.rs#L73",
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
        index: 14761usize,
        id: "3b7496691cdb0f59",
        pattern: "\\b1(s?)\\b",
        engine: "Rust regex",
        url: "https://github.com/akmathur1/Kiku-/blob/cd500ae0f50757d97935d37cc0a43f12261dffc6/src/normalize.rs#L559",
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
        index: 14438usize,
        id: "4569b71a2bd2c241",
        pattern: "\\bsk-proj-[A-Za-z0-9_-]+\\b",
        engine: "Rust regex",
        url: "https://github.com/heidi-dang/heidi-cli/blob/bb7c82799a7fb2d2ebc97be51dd06bb223745505/crates/fdx/src/intelligence/calibration/evaluate.rs#L28",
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
        index: 14861usize,
        id: "79f29dd072191384",
        pattern: "\\bBV[0-9A-Za-z]+\\b",
        engine: "Rust regex",
        url: "https://github.com/Mist-wu/y2b-rs/blob/9bab2ecd1c335c7b666680c550ea003c91b6c084/src/pipeline/upload.rs#L140",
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
        index: 14313usize,
        id: "d26d4d4d882a1229",
        pattern: "\\brun-[0-9a-fA-F-]{36}\\b",
        engine: "Rust regex",
        url: "https://github.com/Dicklesworthstone/pi_agent_rust/blob/b7b5988b3a4ee83cb2baae24c6a44fb182c68e58/src/bin/pi_legacy_capture.rs#L1614",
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
        index: 14689usize,
        id: "0ec8021fda58082e",
        pattern: "[ \\t]+$",
        engine: "Rust regex",
        url: "https://github.com/Dylanmurzello/zed-android-port/blob/1755a0d45865f985bbfa27f65350a840c7df52d2/crates/language/src/buffer_tests.rs#L34",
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
        index: 14468usize,
        id: "18dd5a3c132cd573",
        pattern: "\\?+$",
        engine: "Rust regex",
        url: "https://github.com/colbymchenry/codegraph/blob/6a056ec5db35172f9dc348f87b54ea415aa5169e/codegraph-kernel/src/csharp.rs#L63",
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
        index: 14106usize,
        id: "0db85f826101bc43",
        pattern: "\\*+/$",
        engine: "Rust regex",
        url: "https://github.com/colbymchenry/codegraph/blob/6a056ec5db35172f9dc348f87b54ea415aa5169e/codegraph-kernel/src/docstring.rs#L48",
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
        index: 14174usize,
        id: "20d898ceeffc7d81",
        pattern: "\\.[A-Za-z0-9]{2,}$",
        engine: "Rust regex",
        url: "https://github.com/firecrawl/firecrawl/blob/9bf1242b9562cfc710b85cd74127f2628561737a/apps/api/native/src/crawler.rs#L139",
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
        index: 14108usize,
        id: "8c2ba1fa99c77532",
        pattern: "\\]=*\\]$",
        engine: "Rust regex",
        url: "https://github.com/colbymchenry/codegraph/blob/6a056ec5db35172f9dc348f87b54ea415aa5169e/codegraph-kernel/src/docstring.rs#L50",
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
];
mod measurements {
    use super::*;
    fn setup_native_b011d151a31c7f0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B011D151A31C7F0C,
        GROUP_NAME,
        "count_rust_mail_ews_a_z0_b011d151a31c7f0c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b011d151a31c7f0c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b011d151a31c7f0c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b011d151a31c7f0c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b011d151a31c7f0c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b011d151a31c7f0c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b011d151a31c7f0c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b011d151a31c7f0c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b011d151a31c7f0c)]
    #[bench::space_run(args = (8usize), setup = setup_native_b011d151a31c7f0c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b011d151a31c7f0c)]
    #[bench::alternating(args = (10usize), setup = setup_native_b011d151a31c7f0c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b011d151a31c7f0c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b011d151a31c7f0c)]
    fn native_b011d151a31c7f0c(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b011d151a31c7f0c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b011d151a31c7f0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B011D151A31C7F0C,
        GROUP_NAME,
        "count_rust_mail_ews_a_z0_b011d151a31c7f0c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b011d151a31c7f0c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b011d151a31c7f0c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b011d151a31c7f0c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b011d151a31c7f0c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b011d151a31c7f0c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b011d151a31c7f0c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b011d151a31c7f0c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b011d151a31c7f0c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b011d151a31c7f0c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b011d151a31c7f0c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b011d151a31c7f0c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b011d151a31c7f0c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b011d151a31c7f0c)]
    fn reference_b011d151a31c7f0c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b011d151a31c7f0c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f1dcfb47d1103b9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F1DCFB47D1103B9E,
        GROUP_NAME,
        "count_rust_mail_oauth2_a_z0_f1dcfb47d1103b9e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f1dcfb47d1103b9e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f1dcfb47d1103b9e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f1dcfb47d1103b9e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f1dcfb47d1103b9e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f1dcfb47d1103b9e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f1dcfb47d1103b9e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f1dcfb47d1103b9e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f1dcfb47d1103b9e)]
    #[bench::space_run(args = (8usize), setup = setup_native_f1dcfb47d1103b9e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f1dcfb47d1103b9e)]
    #[bench::alternating(args = (10usize), setup = setup_native_f1dcfb47d1103b9e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f1dcfb47d1103b9e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f1dcfb47d1103b9e)]
    fn native_f1dcfb47d1103b9e(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f1dcfb47d1103b9e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f1dcfb47d1103b9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F1DCFB47D1103B9E,
        GROUP_NAME,
        "count_rust_mail_oauth2_a_z0_f1dcfb47d1103b9e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f1dcfb47d1103b9e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f1dcfb47d1103b9e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f1dcfb47d1103b9e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f1dcfb47d1103b9e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f1dcfb47d1103b9e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f1dcfb47d1103b9e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f1dcfb47d1103b9e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f1dcfb47d1103b9e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f1dcfb47d1103b9e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f1dcfb47d1103b9e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f1dcfb47d1103b9e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f1dcfb47d1103b9e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f1dcfb47d1103b9e)]
    fn reference_f1dcfb47d1103b9e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f1dcfb47d1103b9e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_baeab4183477ac41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BAEAB4183477AC41,
        GROUP_NAME,
        "count_rust_http_localhost_0_9_baeab4183477ac41"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_baeab4183477ac41)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_baeab4183477ac41)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_baeab4183477ac41)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_baeab4183477ac41)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_baeab4183477ac41)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_baeab4183477ac41)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_baeab4183477ac41)]
    #[bench::zero_run(args = (7usize), setup = setup_native_baeab4183477ac41)]
    #[bench::space_run(args = (8usize), setup = setup_native_baeab4183477ac41)]
    #[bench::newline_run(args = (9usize), setup = setup_native_baeab4183477ac41)]
    #[bench::alternating(args = (10usize), setup = setup_native_baeab4183477ac41)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_baeab4183477ac41)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_baeab4183477ac41)]
    fn native_baeab4183477ac41(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_baeab4183477ac41"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_baeab4183477ac41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BAEAB4183477AC41,
        GROUP_NAME,
        "count_rust_http_localhost_0_9_baeab4183477ac41"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_baeab4183477ac41)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_baeab4183477ac41)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_baeab4183477ac41)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_baeab4183477ac41)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_baeab4183477ac41)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_baeab4183477ac41)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_baeab4183477ac41)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_baeab4183477ac41)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_baeab4183477ac41)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_baeab4183477ac41)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_baeab4183477ac41)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_baeab4183477ac41)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_baeab4183477ac41)]
    fn reference_baeab4183477ac41(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_baeab4183477ac41"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2f236e8247114f8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2F236E8247114F8A,
        GROUP_NAME,
        "count_rust_m_44_637_0_2f236e8247114f8a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2f236e8247114f8a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2f236e8247114f8a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2f236e8247114f8a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2f236e8247114f8a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2f236e8247114f8a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2f236e8247114f8a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2f236e8247114f8a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2f236e8247114f8a)]
    #[bench::space_run(args = (8usize), setup = setup_native_2f236e8247114f8a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2f236e8247114f8a)]
    #[bench::alternating(args = (10usize), setup = setup_native_2f236e8247114f8a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2f236e8247114f8a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2f236e8247114f8a)]
    fn native_2f236e8247114f8a(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2f236e8247114f8a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f236e8247114f8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F236E8247114F8A,
        GROUP_NAME,
        "count_rust_m_44_637_0_2f236e8247114f8a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f236e8247114f8a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f236e8247114f8a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f236e8247114f8a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f236e8247114f8a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f236e8247114f8a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f236e8247114f8a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f236e8247114f8a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f236e8247114f8a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f236e8247114f8a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f236e8247114f8a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f236e8247114f8a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f236e8247114f8a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f236e8247114f8a)]
    fn reference_2f236e8247114f8a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f236e8247114f8a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cabb9359518f0b25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CABB9359518F0B25,
        GROUP_NAME,
        "count_rust_pattern_cabb9359518f0b25"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cabb9359518f0b25)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cabb9359518f0b25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cabb9359518f0b25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cabb9359518f0b25)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cabb9359518f0b25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cabb9359518f0b25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cabb9359518f0b25)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cabb9359518f0b25)]
    #[bench::space_run(args = (8usize), setup = setup_native_cabb9359518f0b25)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cabb9359518f0b25)]
    #[bench::alternating(args = (10usize), setup = setup_native_cabb9359518f0b25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cabb9359518f0b25)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cabb9359518f0b25)]
    fn native_cabb9359518f0b25(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cabb9359518f0b25"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cabb9359518f0b25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CABB9359518F0B25,
        GROUP_NAME,
        "count_rust_pattern_cabb9359518f0b25"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cabb9359518f0b25)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cabb9359518f0b25)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cabb9359518f0b25)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cabb9359518f0b25)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cabb9359518f0b25)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cabb9359518f0b25)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cabb9359518f0b25)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cabb9359518f0b25)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cabb9359518f0b25)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cabb9359518f0b25)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cabb9359518f0b25)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cabb9359518f0b25)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cabb9359518f0b25)]
    fn reference_cabb9359518f0b25(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cabb9359518f0b25"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5ed5f46e0d22ace8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5ED5F46E0D22ACE8,
        GROUP_NAME,
        "count_rust_pattern_5ed5f46e0d22ace8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5ed5f46e0d22ace8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5ed5f46e0d22ace8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5ed5f46e0d22ace8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5ed5f46e0d22ace8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5ed5f46e0d22ace8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5ed5f46e0d22ace8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5ed5f46e0d22ace8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5ed5f46e0d22ace8)]
    #[bench::space_run(args = (8usize), setup = setup_native_5ed5f46e0d22ace8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5ed5f46e0d22ace8)]
    #[bench::alternating(args = (10usize), setup = setup_native_5ed5f46e0d22ace8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5ed5f46e0d22ace8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5ed5f46e0d22ace8)]
    fn native_5ed5f46e0d22ace8(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5ed5f46e0d22ace8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5ed5f46e0d22ace8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5ED5F46E0D22ACE8,
        GROUP_NAME,
        "count_rust_pattern_5ed5f46e0d22ace8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5ed5f46e0d22ace8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5ed5f46e0d22ace8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5ed5f46e0d22ace8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5ed5f46e0d22ace8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5ed5f46e0d22ace8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5ed5f46e0d22ace8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5ed5f46e0d22ace8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5ed5f46e0d22ace8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5ed5f46e0d22ace8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5ed5f46e0d22ace8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5ed5f46e0d22ace8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5ed5f46e0d22ace8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5ed5f46e0d22ace8)]
    fn reference_5ed5f46e0d22ace8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5ed5f46e0d22ace8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bda0328ca553d331(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BDA0328CA553D331,
        GROUP_NAME,
        "count_rust_data_application_json_charse_bda0328ca553d331"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bda0328ca553d331)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bda0328ca553d331)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bda0328ca553d331)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bda0328ca553d331)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bda0328ca553d331)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bda0328ca553d331)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bda0328ca553d331)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bda0328ca553d331)]
    #[bench::space_run(args = (8usize), setup = setup_native_bda0328ca553d331)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bda0328ca553d331)]
    #[bench::alternating(args = (10usize), setup = setup_native_bda0328ca553d331)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bda0328ca553d331)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bda0328ca553d331)]
    fn native_bda0328ca553d331(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bda0328ca553d331"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bda0328ca553d331(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BDA0328CA553D331,
        GROUP_NAME,
        "count_rust_data_application_json_charse_bda0328ca553d331"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bda0328ca553d331)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bda0328ca553d331)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bda0328ca553d331)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bda0328ca553d331)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bda0328ca553d331)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bda0328ca553d331)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bda0328ca553d331)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bda0328ca553d331)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bda0328ca553d331)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bda0328ca553d331)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bda0328ca553d331)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bda0328ca553d331)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bda0328ca553d331)]
    fn reference_bda0328ca553d331(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bda0328ca553d331"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7b02c71315f872f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7B02C71315F872F1,
        GROUP_NAME,
        "count_rust_https_www_a_za_7b02c71315f872f1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7b02c71315f872f1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7b02c71315f872f1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7b02c71315f872f1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7b02c71315f872f1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7b02c71315f872f1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7b02c71315f872f1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7b02c71315f872f1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7b02c71315f872f1)]
    #[bench::space_run(args = (8usize), setup = setup_native_7b02c71315f872f1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7b02c71315f872f1)]
    #[bench::alternating(args = (10usize), setup = setup_native_7b02c71315f872f1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7b02c71315f872f1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7b02c71315f872f1)]
    fn native_7b02c71315f872f1(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7b02c71315f872f1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b02c71315f872f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B02C71315F872F1,
        GROUP_NAME,
        "count_rust_https_www_a_za_7b02c71315f872f1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b02c71315f872f1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b02c71315f872f1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b02c71315f872f1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b02c71315f872f1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b02c71315f872f1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b02c71315f872f1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b02c71315f872f1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b02c71315f872f1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b02c71315f872f1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b02c71315f872f1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b02c71315f872f1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b02c71315f872f1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b02c71315f872f1)]
    fn reference_7b02c71315f872f1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b02c71315f872f1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_46438c1a50e6de25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_46438C1A50E6DE25,
        GROUP_NAME,
        "count_rust_i_bwarn_ing_b_46438c1a50e6de25"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_46438c1a50e6de25)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_46438c1a50e6de25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_46438c1a50e6de25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_46438c1a50e6de25)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_46438c1a50e6de25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_46438c1a50e6de25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_46438c1a50e6de25)]
    #[bench::zero_run(args = (7usize), setup = setup_native_46438c1a50e6de25)]
    #[bench::space_run(args = (8usize), setup = setup_native_46438c1a50e6de25)]
    #[bench::newline_run(args = (9usize), setup = setup_native_46438c1a50e6de25)]
    #[bench::alternating(args = (10usize), setup = setup_native_46438c1a50e6de25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_46438c1a50e6de25)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_46438c1a50e6de25)]
    fn native_46438c1a50e6de25(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_46438c1a50e6de25"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_46438c1a50e6de25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_46438C1A50E6DE25,
        GROUP_NAME,
        "count_rust_i_bwarn_ing_b_46438c1a50e6de25"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_46438c1a50e6de25)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_46438c1a50e6de25)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_46438c1a50e6de25)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_46438c1a50e6de25)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_46438c1a50e6de25)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_46438c1a50e6de25)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_46438c1a50e6de25)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_46438c1a50e6de25)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_46438c1a50e6de25)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_46438c1a50e6de25)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_46438c1a50e6de25)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_46438c1a50e6de25)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_46438c1a50e6de25)]
    fn reference_46438c1a50e6de25(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_46438c1a50e6de25"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f992e7048ec926d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F992E7048EC926D8,
        GROUP_NAME,
        "count_rust_i_bhand_off_b_f992e7048ec926d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f992e7048ec926d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f992e7048ec926d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f992e7048ec926d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f992e7048ec926d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f992e7048ec926d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f992e7048ec926d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f992e7048ec926d8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f992e7048ec926d8)]
    #[bench::space_run(args = (8usize), setup = setup_native_f992e7048ec926d8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f992e7048ec926d8)]
    #[bench::alternating(args = (10usize), setup = setup_native_f992e7048ec926d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f992e7048ec926d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f992e7048ec926d8)]
    fn native_f992e7048ec926d8(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f992e7048ec926d8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f992e7048ec926d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F992E7048EC926D8,
        GROUP_NAME,
        "count_rust_i_bhand_off_b_f992e7048ec926d8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f992e7048ec926d8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f992e7048ec926d8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f992e7048ec926d8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f992e7048ec926d8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f992e7048ec926d8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f992e7048ec926d8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f992e7048ec926d8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f992e7048ec926d8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f992e7048ec926d8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f992e7048ec926d8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f992e7048ec926d8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f992e7048ec926d8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f992e7048ec926d8)]
    fn reference_f992e7048ec926d8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f992e7048ec926d8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_40073a3f298728b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_40073A3F298728B4,
        GROUP_NAME,
        "count_rust_b_a_za_z0_40073a3f298728b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_40073a3f298728b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_40073a3f298728b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_40073a3f298728b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_40073a3f298728b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_40073a3f298728b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_40073a3f298728b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_40073a3f298728b4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_40073a3f298728b4)]
    #[bench::space_run(args = (8usize), setup = setup_native_40073a3f298728b4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_40073a3f298728b4)]
    #[bench::alternating(args = (10usize), setup = setup_native_40073a3f298728b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_40073a3f298728b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_40073a3f298728b4)]
    fn native_40073a3f298728b4(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_40073a3f298728b4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_40073a3f298728b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_40073A3F298728B4,
        GROUP_NAME,
        "count_rust_b_a_za_z0_40073a3f298728b4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_40073a3f298728b4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_40073a3f298728b4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_40073a3f298728b4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_40073a3f298728b4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_40073a3f298728b4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_40073a3f298728b4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_40073a3f298728b4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_40073a3f298728b4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_40073a3f298728b4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_40073a3f298728b4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_40073a3f298728b4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_40073a3f298728b4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_40073a3f298728b4)]
    fn reference_40073a3f298728b4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_40073a3f298728b4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c6f3715c46ac0049(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C6F3715C46AC0049,
        GROUP_NAME,
        "count_rust_b_a_za_z0_c6f3715c46ac0049"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c6f3715c46ac0049)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c6f3715c46ac0049)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c6f3715c46ac0049)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c6f3715c46ac0049)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c6f3715c46ac0049)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c6f3715c46ac0049)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c6f3715c46ac0049)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c6f3715c46ac0049)]
    #[bench::space_run(args = (8usize), setup = setup_native_c6f3715c46ac0049)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c6f3715c46ac0049)]
    #[bench::alternating(args = (10usize), setup = setup_native_c6f3715c46ac0049)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c6f3715c46ac0049)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c6f3715c46ac0049)]
    fn native_c6f3715c46ac0049(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c6f3715c46ac0049"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c6f3715c46ac0049(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C6F3715C46AC0049,
        GROUP_NAME,
        "count_rust_b_a_za_z0_c6f3715c46ac0049"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c6f3715c46ac0049)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c6f3715c46ac0049)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c6f3715c46ac0049)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c6f3715c46ac0049)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c6f3715c46ac0049)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c6f3715c46ac0049)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c6f3715c46ac0049)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c6f3715c46ac0049)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c6f3715c46ac0049)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c6f3715c46ac0049)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c6f3715c46ac0049)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c6f3715c46ac0049)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c6f3715c46ac0049)]
    fn reference_c6f3715c46ac0049(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c6f3715c46ac0049"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e129f6dc3a0dca46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E129F6DC3A0DCA46,
        GROUP_NAME,
        "count_rust_b_a_za_z0_e129f6dc3a0dca46"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e129f6dc3a0dca46)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e129f6dc3a0dca46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e129f6dc3a0dca46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e129f6dc3a0dca46)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e129f6dc3a0dca46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e129f6dc3a0dca46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e129f6dc3a0dca46)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e129f6dc3a0dca46)]
    #[bench::space_run(args = (8usize), setup = setup_native_e129f6dc3a0dca46)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e129f6dc3a0dca46)]
    #[bench::alternating(args = (10usize), setup = setup_native_e129f6dc3a0dca46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e129f6dc3a0dca46)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e129f6dc3a0dca46)]
    fn native_e129f6dc3a0dca46(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e129f6dc3a0dca46"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e129f6dc3a0dca46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E129F6DC3A0DCA46,
        GROUP_NAME,
        "count_rust_b_a_za_z0_e129f6dc3a0dca46"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e129f6dc3a0dca46)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e129f6dc3a0dca46)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e129f6dc3a0dca46)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e129f6dc3a0dca46)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e129f6dc3a0dca46)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e129f6dc3a0dca46)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e129f6dc3a0dca46)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e129f6dc3a0dca46)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e129f6dc3a0dca46)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e129f6dc3a0dca46)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e129f6dc3a0dca46)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e129f6dc3a0dca46)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e129f6dc3a0dca46)]
    fn reference_e129f6dc3a0dca46(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e129f6dc3a0dca46"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9f92c47b5fd9a696(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9F92C47B5FD9A696,
        GROUP_NAME,
        "count_rust_b_0_9a_fa_9f92c47b5fd9a696"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9f92c47b5fd9a696)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9f92c47b5fd9a696)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9f92c47b5fd9a696)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9f92c47b5fd9a696)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9f92c47b5fd9a696)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9f92c47b5fd9a696)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9f92c47b5fd9a696)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9f92c47b5fd9a696)]
    #[bench::space_run(args = (8usize), setup = setup_native_9f92c47b5fd9a696)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9f92c47b5fd9a696)]
    #[bench::alternating(args = (10usize), setup = setup_native_9f92c47b5fd9a696)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9f92c47b5fd9a696)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9f92c47b5fd9a696)]
    fn native_9f92c47b5fd9a696(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9f92c47b5fd9a696"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9f92c47b5fd9a696(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9F92C47B5FD9A696,
        GROUP_NAME,
        "count_rust_b_0_9a_fa_9f92c47b5fd9a696"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9f92c47b5fd9a696)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9f92c47b5fd9a696)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9f92c47b5fd9a696)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9f92c47b5fd9a696)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9f92c47b5fd9a696)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9f92c47b5fd9a696)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9f92c47b5fd9a696)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9f92c47b5fd9a696)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9f92c47b5fd9a696)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9f92c47b5fd9a696)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9f92c47b5fd9a696)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9f92c47b5fd9a696)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9f92c47b5fd9a696)]
    fn reference_9f92c47b5fd9a696(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9f92c47b5fd9a696"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a43f289be6c01816(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A43F289BE6C01816,
        GROUP_NAME,
        "count_rust_i_b_0_9a_a43f289be6c01816"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a43f289be6c01816)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a43f289be6c01816)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a43f289be6c01816)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a43f289be6c01816)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a43f289be6c01816)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a43f289be6c01816)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a43f289be6c01816)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a43f289be6c01816)]
    #[bench::space_run(args = (8usize), setup = setup_native_a43f289be6c01816)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a43f289be6c01816)]
    #[bench::alternating(args = (10usize), setup = setup_native_a43f289be6c01816)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a43f289be6c01816)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a43f289be6c01816)]
    fn native_a43f289be6c01816(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a43f289be6c01816"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a43f289be6c01816(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A43F289BE6C01816,
        GROUP_NAME,
        "count_rust_i_b_0_9a_a43f289be6c01816"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a43f289be6c01816)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a43f289be6c01816)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a43f289be6c01816)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a43f289be6c01816)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a43f289be6c01816)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a43f289be6c01816)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a43f289be6c01816)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a43f289be6c01816)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a43f289be6c01816)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a43f289be6c01816)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a43f289be6c01816)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a43f289be6c01816)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a43f289be6c01816)]
    fn reference_a43f289be6c01816(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a43f289be6c01816"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b151824ae6bba17b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B151824AE6BBA17B,
        GROUP_NAME,
        "count_rust_m_b_0_9_b151824ae6bba17b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b151824ae6bba17b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b151824ae6bba17b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b151824ae6bba17b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b151824ae6bba17b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b151824ae6bba17b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b151824ae6bba17b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b151824ae6bba17b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b151824ae6bba17b)]
    #[bench::space_run(args = (8usize), setup = setup_native_b151824ae6bba17b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b151824ae6bba17b)]
    #[bench::alternating(args = (10usize), setup = setup_native_b151824ae6bba17b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b151824ae6bba17b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b151824ae6bba17b)]
    fn native_b151824ae6bba17b(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b151824ae6bba17b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b151824ae6bba17b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B151824AE6BBA17B,
        GROUP_NAME,
        "count_rust_m_b_0_9_b151824ae6bba17b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b151824ae6bba17b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b151824ae6bba17b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b151824ae6bba17b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b151824ae6bba17b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b151824ae6bba17b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b151824ae6bba17b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b151824ae6bba17b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b151824ae6bba17b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b151824ae6bba17b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b151824ae6bba17b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b151824ae6bba17b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b151824ae6bba17b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b151824ae6bba17b)]
    fn reference_b151824ae6bba17b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b151824ae6bba17b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0f5cc9aaab9f03de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0F5CC9AAAB9F03DE,
        GROUP_NAME,
        "count_rust_blevel_a_za_z_0f5cc9aaab9f03de"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0f5cc9aaab9f03de)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0f5cc9aaab9f03de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0f5cc9aaab9f03de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0f5cc9aaab9f03de)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0f5cc9aaab9f03de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0f5cc9aaab9f03de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0f5cc9aaab9f03de)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0f5cc9aaab9f03de)]
    #[bench::space_run(args = (8usize), setup = setup_native_0f5cc9aaab9f03de)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0f5cc9aaab9f03de)]
    #[bench::alternating(args = (10usize), setup = setup_native_0f5cc9aaab9f03de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0f5cc9aaab9f03de)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0f5cc9aaab9f03de)]
    fn native_0f5cc9aaab9f03de(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0f5cc9aaab9f03de"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f5cc9aaab9f03de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F5CC9AAAB9F03DE,
        GROUP_NAME,
        "count_rust_blevel_a_za_z_0f5cc9aaab9f03de"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f5cc9aaab9f03de)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f5cc9aaab9f03de)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f5cc9aaab9f03de)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f5cc9aaab9f03de)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f5cc9aaab9f03de)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f5cc9aaab9f03de)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f5cc9aaab9f03de)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f5cc9aaab9f03de)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f5cc9aaab9f03de)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f5cc9aaab9f03de)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f5cc9aaab9f03de)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f5cc9aaab9f03de)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f5cc9aaab9f03de)]
    fn reference_0f5cc9aaab9f03de(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f5cc9aaab9f03de"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3b7496691cdb0f59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3B7496691CDB0F59,
        GROUP_NAME,
        "count_rust_b1_s_b_3b7496691cdb0f59"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3b7496691cdb0f59)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3b7496691cdb0f59)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3b7496691cdb0f59)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3b7496691cdb0f59)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3b7496691cdb0f59)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3b7496691cdb0f59)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3b7496691cdb0f59)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3b7496691cdb0f59)]
    #[bench::space_run(args = (8usize), setup = setup_native_3b7496691cdb0f59)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3b7496691cdb0f59)]
    #[bench::alternating(args = (10usize), setup = setup_native_3b7496691cdb0f59)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3b7496691cdb0f59)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3b7496691cdb0f59)]
    fn native_3b7496691cdb0f59(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3b7496691cdb0f59"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3b7496691cdb0f59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3B7496691CDB0F59,
        GROUP_NAME,
        "count_rust_b1_s_b_3b7496691cdb0f59"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3b7496691cdb0f59)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3b7496691cdb0f59)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3b7496691cdb0f59)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3b7496691cdb0f59)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3b7496691cdb0f59)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3b7496691cdb0f59)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3b7496691cdb0f59)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3b7496691cdb0f59)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3b7496691cdb0f59)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3b7496691cdb0f59)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3b7496691cdb0f59)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3b7496691cdb0f59)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3b7496691cdb0f59)]
    fn reference_3b7496691cdb0f59(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3b7496691cdb0f59"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4569b71a2bd2c241(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4569B71A2BD2C241,
        GROUP_NAME,
        "count_rust_bsk_proj_a_za_4569b71a2bd2c241"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4569b71a2bd2c241)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4569b71a2bd2c241)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4569b71a2bd2c241)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4569b71a2bd2c241)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4569b71a2bd2c241)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4569b71a2bd2c241)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4569b71a2bd2c241)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4569b71a2bd2c241)]
    #[bench::space_run(args = (8usize), setup = setup_native_4569b71a2bd2c241)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4569b71a2bd2c241)]
    #[bench::alternating(args = (10usize), setup = setup_native_4569b71a2bd2c241)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4569b71a2bd2c241)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4569b71a2bd2c241)]
    fn native_4569b71a2bd2c241(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4569b71a2bd2c241"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4569b71a2bd2c241(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4569B71A2BD2C241,
        GROUP_NAME,
        "count_rust_bsk_proj_a_za_4569b71a2bd2c241"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4569b71a2bd2c241)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4569b71a2bd2c241)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4569b71a2bd2c241)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4569b71a2bd2c241)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4569b71a2bd2c241)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4569b71a2bd2c241)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4569b71a2bd2c241)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4569b71a2bd2c241)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4569b71a2bd2c241)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4569b71a2bd2c241)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4569b71a2bd2c241)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4569b71a2bd2c241)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4569b71a2bd2c241)]
    fn reference_4569b71a2bd2c241(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4569b71a2bd2c241"
        );
        std::hint::black_box(result)
    }
    fn setup_native_79f29dd072191384(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_79F29DD072191384,
        GROUP_NAME,
        "count_rust_bbv_0_9a_za_79f29dd072191384"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_79f29dd072191384)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_79f29dd072191384)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_79f29dd072191384)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_79f29dd072191384)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_79f29dd072191384)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_79f29dd072191384)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_79f29dd072191384)]
    #[bench::zero_run(args = (7usize), setup = setup_native_79f29dd072191384)]
    #[bench::space_run(args = (8usize), setup = setup_native_79f29dd072191384)]
    #[bench::newline_run(args = (9usize), setup = setup_native_79f29dd072191384)]
    #[bench::alternating(args = (10usize), setup = setup_native_79f29dd072191384)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_79f29dd072191384)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_79f29dd072191384)]
    fn native_79f29dd072191384(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_79f29dd072191384"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_79f29dd072191384(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_79F29DD072191384,
        GROUP_NAME,
        "count_rust_bbv_0_9a_za_79f29dd072191384"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_79f29dd072191384)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_79f29dd072191384)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_79f29dd072191384)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_79f29dd072191384)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_79f29dd072191384)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_79f29dd072191384)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_79f29dd072191384)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_79f29dd072191384)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_79f29dd072191384)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_79f29dd072191384)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_79f29dd072191384)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_79f29dd072191384)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_79f29dd072191384)]
    fn reference_79f29dd072191384(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_79f29dd072191384"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d26d4d4d882a1229(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D26D4D4D882A1229,
        GROUP_NAME,
        "count_rust_brun_0_9a_fa_d26d4d4d882a1229"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d26d4d4d882a1229)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d26d4d4d882a1229)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d26d4d4d882a1229)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d26d4d4d882a1229)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d26d4d4d882a1229)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d26d4d4d882a1229)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d26d4d4d882a1229)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d26d4d4d882a1229)]
    #[bench::space_run(args = (8usize), setup = setup_native_d26d4d4d882a1229)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d26d4d4d882a1229)]
    #[bench::alternating(args = (10usize), setup = setup_native_d26d4d4d882a1229)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d26d4d4d882a1229)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d26d4d4d882a1229)]
    fn native_d26d4d4d882a1229(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d26d4d4d882a1229"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d26d4d4d882a1229(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D26D4D4D882A1229,
        GROUP_NAME,
        "count_rust_brun_0_9a_fa_d26d4d4d882a1229"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d26d4d4d882a1229)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d26d4d4d882a1229)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d26d4d4d882a1229)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d26d4d4d882a1229)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d26d4d4d882a1229)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d26d4d4d882a1229)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d26d4d4d882a1229)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d26d4d4d882a1229)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d26d4d4d882a1229)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d26d4d4d882a1229)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d26d4d4d882a1229)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d26d4d4d882a1229)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d26d4d4d882a1229)]
    fn reference_d26d4d4d882a1229(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d26d4d4d882a1229"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0ec8021fda58082e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_0EC8021FDA58082E, GROUP_NAME, "count_rust_t_0ec8021fda58082e")]
    #[bench::empty(args = (0usize), setup = setup_native_0ec8021fda58082e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0ec8021fda58082e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0ec8021fda58082e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0ec8021fda58082e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0ec8021fda58082e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0ec8021fda58082e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0ec8021fda58082e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0ec8021fda58082e)]
    #[bench::space_run(args = (8usize), setup = setup_native_0ec8021fda58082e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0ec8021fda58082e)]
    #[bench::alternating(args = (10usize), setup = setup_native_0ec8021fda58082e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0ec8021fda58082e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0ec8021fda58082e)]
    fn native_0ec8021fda58082e(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0ec8021fda58082e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0ec8021fda58082e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0EC8021FDA58082E,
        GROUP_NAME,
        "count_rust_t_0ec8021fda58082e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0ec8021fda58082e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0ec8021fda58082e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0ec8021fda58082e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0ec8021fda58082e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0ec8021fda58082e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0ec8021fda58082e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0ec8021fda58082e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0ec8021fda58082e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0ec8021fda58082e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0ec8021fda58082e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0ec8021fda58082e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0ec8021fda58082e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0ec8021fda58082e)]
    fn reference_0ec8021fda58082e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0ec8021fda58082e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_18dd5a3c132cd573(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_18DD5A3C132CD573,
        GROUP_NAME,
        "count_rust_pattern_18dd5a3c132cd573"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_18dd5a3c132cd573)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_18dd5a3c132cd573)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_18dd5a3c132cd573)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_18dd5a3c132cd573)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_18dd5a3c132cd573)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_18dd5a3c132cd573)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_18dd5a3c132cd573)]
    #[bench::zero_run(args = (7usize), setup = setup_native_18dd5a3c132cd573)]
    #[bench::space_run(args = (8usize), setup = setup_native_18dd5a3c132cd573)]
    #[bench::newline_run(args = (9usize), setup = setup_native_18dd5a3c132cd573)]
    #[bench::alternating(args = (10usize), setup = setup_native_18dd5a3c132cd573)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_18dd5a3c132cd573)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_18dd5a3c132cd573)]
    fn native_18dd5a3c132cd573(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_18dd5a3c132cd573"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_18dd5a3c132cd573(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_18DD5A3C132CD573,
        GROUP_NAME,
        "count_rust_pattern_18dd5a3c132cd573"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_18dd5a3c132cd573)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_18dd5a3c132cd573)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_18dd5a3c132cd573)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_18dd5a3c132cd573)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_18dd5a3c132cd573)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_18dd5a3c132cd573)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_18dd5a3c132cd573)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_18dd5a3c132cd573)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_18dd5a3c132cd573)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_18dd5a3c132cd573)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_18dd5a3c132cd573)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_18dd5a3c132cd573)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_18dd5a3c132cd573)]
    fn reference_18dd5a3c132cd573(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_18dd5a3c132cd573"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0db85f826101bc43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0DB85F826101BC43,
        GROUP_NAME,
        "count_rust_pattern_0db85f826101bc43"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0db85f826101bc43)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0db85f826101bc43)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0db85f826101bc43)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0db85f826101bc43)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0db85f826101bc43)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0db85f826101bc43)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0db85f826101bc43)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0db85f826101bc43)]
    #[bench::space_run(args = (8usize), setup = setup_native_0db85f826101bc43)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0db85f826101bc43)]
    #[bench::alternating(args = (10usize), setup = setup_native_0db85f826101bc43)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0db85f826101bc43)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0db85f826101bc43)]
    fn native_0db85f826101bc43(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0db85f826101bc43"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0db85f826101bc43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0DB85F826101BC43,
        GROUP_NAME,
        "count_rust_pattern_0db85f826101bc43"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0db85f826101bc43)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0db85f826101bc43)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0db85f826101bc43)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0db85f826101bc43)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0db85f826101bc43)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0db85f826101bc43)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0db85f826101bc43)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0db85f826101bc43)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0db85f826101bc43)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0db85f826101bc43)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0db85f826101bc43)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0db85f826101bc43)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0db85f826101bc43)]
    fn reference_0db85f826101bc43(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0db85f826101bc43"
        );
        std::hint::black_box(result)
    }
    fn setup_native_20d898ceeffc7d81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_20D898CEEFFC7D81,
        GROUP_NAME,
        "count_rust_a_za_z0_9_20d898ceeffc7d81"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_20d898ceeffc7d81)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_20d898ceeffc7d81)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_20d898ceeffc7d81)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_20d898ceeffc7d81)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_20d898ceeffc7d81)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_20d898ceeffc7d81)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_20d898ceeffc7d81)]
    #[bench::zero_run(args = (7usize), setup = setup_native_20d898ceeffc7d81)]
    #[bench::space_run(args = (8usize), setup = setup_native_20d898ceeffc7d81)]
    #[bench::newline_run(args = (9usize), setup = setup_native_20d898ceeffc7d81)]
    #[bench::alternating(args = (10usize), setup = setup_native_20d898ceeffc7d81)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_20d898ceeffc7d81)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_20d898ceeffc7d81)]
    fn native_20d898ceeffc7d81(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_20d898ceeffc7d81"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_20d898ceeffc7d81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_20D898CEEFFC7D81,
        GROUP_NAME,
        "count_rust_a_za_z0_9_20d898ceeffc7d81"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_20d898ceeffc7d81)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_20d898ceeffc7d81)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_20d898ceeffc7d81)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_20d898ceeffc7d81)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_20d898ceeffc7d81)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_20d898ceeffc7d81)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_20d898ceeffc7d81)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_20d898ceeffc7d81)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_20d898ceeffc7d81)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_20d898ceeffc7d81)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_20d898ceeffc7d81)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_20d898ceeffc7d81)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_20d898ceeffc7d81)]
    fn reference_20d898ceeffc7d81(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_20d898ceeffc7d81"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8c2ba1fa99c77532(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8C2BA1FA99C77532,
        GROUP_NAME,
        "count_rust_pattern_8c2ba1fa99c77532"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8c2ba1fa99c77532)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8c2ba1fa99c77532)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8c2ba1fa99c77532)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8c2ba1fa99c77532)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8c2ba1fa99c77532)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8c2ba1fa99c77532)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8c2ba1fa99c77532)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8c2ba1fa99c77532)]
    #[bench::space_run(args = (8usize), setup = setup_native_8c2ba1fa99c77532)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8c2ba1fa99c77532)]
    #[bench::alternating(args = (10usize), setup = setup_native_8c2ba1fa99c77532)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8c2ba1fa99c77532)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8c2ba1fa99c77532)]
    fn native_8c2ba1fa99c77532(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8c2ba1fa99c77532"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8c2ba1fa99c77532(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8C2BA1FA99C77532,
        GROUP_NAME,
        "count_rust_pattern_8c2ba1fa99c77532"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8c2ba1fa99c77532)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8c2ba1fa99c77532)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8c2ba1fa99c77532)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8c2ba1fa99c77532)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8c2ba1fa99c77532)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8c2ba1fa99c77532)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8c2ba1fa99c77532)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8c2ba1fa99c77532)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8c2ba1fa99c77532)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8c2ba1fa99c77532)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8c2ba1fa99c77532)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8c2ba1fa99c77532)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8c2ba1fa99c77532)]
    fn reference_8c2ba1fa99c77532(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8c2ba1fa99c77532"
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
                criterion::BenchmarkId::new(NATIVE_B011D151A31C7F0C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b011d151a31c7f0c(regime);
                    bencher.iter(|| native_b011d151a31c7f0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B011D151A31C7F0C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b011d151a31c7f0c(regime);
                    bencher.iter(|| reference_b011d151a31c7f0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F1DCFB47D1103B9E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f1dcfb47d1103b9e(regime);
                    bencher.iter(|| native_f1dcfb47d1103b9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F1DCFB47D1103B9E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f1dcfb47d1103b9e(regime);
                    bencher.iter(|| reference_f1dcfb47d1103b9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BAEAB4183477AC41.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_baeab4183477ac41(regime);
                    bencher.iter(|| native_baeab4183477ac41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BAEAB4183477AC41.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_baeab4183477ac41(regime);
                    bencher.iter(|| reference_baeab4183477ac41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2F236E8247114F8A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2f236e8247114f8a(regime);
                    bencher.iter(|| native_2f236e8247114f8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F236E8247114F8A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f236e8247114f8a(regime);
                    bencher.iter(|| reference_2f236e8247114f8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CABB9359518F0B25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cabb9359518f0b25(regime);
                    bencher.iter(|| native_cabb9359518f0b25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CABB9359518F0B25.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cabb9359518f0b25(regime);
                    bencher.iter(|| reference_cabb9359518f0b25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5ED5F46E0D22ACE8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5ed5f46e0d22ace8(regime);
                    bencher.iter(|| native_5ed5f46e0d22ace8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5ED5F46E0D22ACE8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5ed5f46e0d22ace8(regime);
                    bencher.iter(|| reference_5ed5f46e0d22ace8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BDA0328CA553D331.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bda0328ca553d331(regime);
                    bencher.iter(|| native_bda0328ca553d331(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BDA0328CA553D331.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bda0328ca553d331(regime);
                    bencher.iter(|| reference_bda0328ca553d331(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7B02C71315F872F1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7b02c71315f872f1(regime);
                    bencher.iter(|| native_7b02c71315f872f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B02C71315F872F1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b02c71315f872f1(regime);
                    bencher.iter(|| reference_7b02c71315f872f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_46438C1A50E6DE25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_46438c1a50e6de25(regime);
                    bencher.iter(|| native_46438c1a50e6de25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_46438C1A50E6DE25.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_46438c1a50e6de25(regime);
                    bencher.iter(|| reference_46438c1a50e6de25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F992E7048EC926D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f992e7048ec926d8(regime);
                    bencher.iter(|| native_f992e7048ec926d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F992E7048EC926D8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f992e7048ec926d8(regime);
                    bencher.iter(|| reference_f992e7048ec926d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_40073A3F298728B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_40073a3f298728b4(regime);
                    bencher.iter(|| native_40073a3f298728b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_40073A3F298728B4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_40073a3f298728b4(regime);
                    bencher.iter(|| reference_40073a3f298728b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C6F3715C46AC0049.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c6f3715c46ac0049(regime);
                    bencher.iter(|| native_c6f3715c46ac0049(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C6F3715C46AC0049.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c6f3715c46ac0049(regime);
                    bencher.iter(|| reference_c6f3715c46ac0049(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E129F6DC3A0DCA46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e129f6dc3a0dca46(regime);
                    bencher.iter(|| native_e129f6dc3a0dca46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E129F6DC3A0DCA46.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e129f6dc3a0dca46(regime);
                    bencher.iter(|| reference_e129f6dc3a0dca46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9F92C47B5FD9A696.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9f92c47b5fd9a696(regime);
                    bencher.iter(|| native_9f92c47b5fd9a696(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9F92C47B5FD9A696.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9f92c47b5fd9a696(regime);
                    bencher.iter(|| reference_9f92c47b5fd9a696(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A43F289BE6C01816.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a43f289be6c01816(regime);
                    bencher.iter(|| native_a43f289be6c01816(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A43F289BE6C01816.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a43f289be6c01816(regime);
                    bencher.iter(|| reference_a43f289be6c01816(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B151824AE6BBA17B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b151824ae6bba17b(regime);
                    bencher.iter(|| native_b151824ae6bba17b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B151824AE6BBA17B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b151824ae6bba17b(regime);
                    bencher.iter(|| reference_b151824ae6bba17b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0F5CC9AAAB9F03DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0f5cc9aaab9f03de(regime);
                    bencher.iter(|| native_0f5cc9aaab9f03de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F5CC9AAAB9F03DE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f5cc9aaab9f03de(regime);
                    bencher.iter(|| reference_0f5cc9aaab9f03de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3B7496691CDB0F59.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3b7496691cdb0f59(regime);
                    bencher.iter(|| native_3b7496691cdb0f59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3B7496691CDB0F59.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3b7496691cdb0f59(regime);
                    bencher.iter(|| reference_3b7496691cdb0f59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4569B71A2BD2C241.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4569b71a2bd2c241(regime);
                    bencher.iter(|| native_4569b71a2bd2c241(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4569B71A2BD2C241.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4569b71a2bd2c241(regime);
                    bencher.iter(|| reference_4569b71a2bd2c241(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_79F29DD072191384.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_79f29dd072191384(regime);
                    bencher.iter(|| native_79f29dd072191384(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_79F29DD072191384.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_79f29dd072191384(regime);
                    bencher.iter(|| reference_79f29dd072191384(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D26D4D4D882A1229.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d26d4d4d882a1229(regime);
                    bencher.iter(|| native_d26d4d4d882a1229(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D26D4D4D882A1229.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d26d4d4d882a1229(regime);
                    bencher.iter(|| reference_d26d4d4d882a1229(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0EC8021FDA58082E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0ec8021fda58082e(regime);
                    bencher.iter(|| native_0ec8021fda58082e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0EC8021FDA58082E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0ec8021fda58082e(regime);
                    bencher.iter(|| reference_0ec8021fda58082e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_18DD5A3C132CD573.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_18dd5a3c132cd573(regime);
                    bencher.iter(|| native_18dd5a3c132cd573(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_18DD5A3C132CD573.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_18dd5a3c132cd573(regime);
                    bencher.iter(|| reference_18dd5a3c132cd573(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0DB85F826101BC43.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0db85f826101bc43(regime);
                    bencher.iter(|| native_0db85f826101bc43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0DB85F826101BC43.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0db85f826101bc43(regime);
                    bencher.iter(|| reference_0db85f826101bc43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_20D898CEEFFC7D81.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_20d898ceeffc7d81(regime);
                    bencher.iter(|| native_20d898ceeffc7d81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_20D898CEEFFC7D81.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_20d898ceeffc7d81(regime);
                    bencher.iter(|| reference_20d898ceeffc7d81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8C2BA1FA99C77532.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8c2ba1fa99c77532(regime);
                    bencher.iter(|| native_8c2ba1fa99c77532(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8C2BA1FA99C77532.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8c2ba1fa99c77532(regime);
                    bencher.iter(|| reference_8c2ba1fa99c77532(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_B011D151A31C7F0C , REFERENCE_B011D151A31C7F0C , NATIVE_F1DCFB47D1103B9E , REFERENCE_F1DCFB47D1103B9E , NATIVE_BAEAB4183477AC41 , REFERENCE_BAEAB4183477AC41 , NATIVE_2F236E8247114F8A , REFERENCE_2F236E8247114F8A , NATIVE_CABB9359518F0B25 , REFERENCE_CABB9359518F0B25 , NATIVE_5ED5F46E0D22ACE8 , REFERENCE_5ED5F46E0D22ACE8 , NATIVE_BDA0328CA553D331 , REFERENCE_BDA0328CA553D331 , NATIVE_7B02C71315F872F1 , REFERENCE_7B02C71315F872F1 , NATIVE_46438C1A50E6DE25 , REFERENCE_46438C1A50E6DE25 , NATIVE_F992E7048EC926D8 , REFERENCE_F992E7048EC926D8 , NATIVE_40073A3F298728B4 , REFERENCE_40073A3F298728B4 , NATIVE_C6F3715C46AC0049 , REFERENCE_C6F3715C46AC0049 , NATIVE_E129F6DC3A0DCA46 , REFERENCE_E129F6DC3A0DCA46 , NATIVE_9F92C47B5FD9A696 , REFERENCE_9F92C47B5FD9A696 , NATIVE_A43F289BE6C01816 , REFERENCE_A43F289BE6C01816 , NATIVE_B151824AE6BBA17B , REFERENCE_B151824AE6BBA17B , NATIVE_0F5CC9AAAB9F03DE , REFERENCE_0F5CC9AAAB9F03DE , NATIVE_3B7496691CDB0F59 , REFERENCE_3B7496691CDB0F59 , NATIVE_4569B71A2BD2C241 , REFERENCE_4569B71A2BD2C241 , NATIVE_79F29DD072191384 , REFERENCE_79F29DD072191384 , NATIVE_D26D4D4D882A1229 , REFERENCE_D26D4D4D882A1229 , NATIVE_0EC8021FDA58082E , REFERENCE_0EC8021FDA58082E , NATIVE_18DD5A3C132CD573 , REFERENCE_18DD5A3C132CD573 , NATIVE_0DB85F826101BC43 , REFERENCE_0DB85F826101BC43 , NATIVE_20D898CEEFFC7D81 , REFERENCE_20D898CEEFFC7D81 , NATIVE_8C2BA1FA99C77532 , REFERENCE_8C2BA1FA99C77532] , } , } ,);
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
