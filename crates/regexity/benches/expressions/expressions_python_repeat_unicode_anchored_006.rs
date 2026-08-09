//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_repeat_unicode_anchored_006";
regexity::regex!(Native0, "^utun\\d+$", dialect = Python);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^utun\\d+$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^ACKBIG\\s+seq=(\\d+)\\s+orig=([A-Za-z0-9_\\-]+)\\s+len=(\\d+)\\s+recv_at=(\\S+)",
    dialect = Python
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^ACKBIG\\s+seq=(\\d+)\\s+orig=([A-Za-z0-9_\\-]+)\\s+len=(\\d+)\\s+recv_at=(\\S+)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^PINGBIG\\s+seq=(\\d+)\\s+from=([A-Za-z0-9_\\-]+)\\s+want=(\\d+)\\s*$",
    dialect = Python
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^PINGBIG\\s+seq=(\\d+)\\s+from=([A-Za-z0-9_\\-]+)\\s+want=(\\d+)\\s*$",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^ACK\\s+seq=(\\d+)\\s+orig=([A-Za-z0-9_\\-]+)\\s+recv_at=(\\S+)\\s*$",
    dialect = Python
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "^ACK\\s+seq=(\\d+)\\s+orig=([A-Za-z0-9_\\-]+)\\s+recv_at=(\\S+)\\s*$",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^PING\\s+seq=(\\d+)\\s+from=([A-Za-z0-9_\\-]+)\\s*$",
    dialect = Python
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^PING\\s+seq=(\\d+)\\s+from=([A-Za-z0-9_\\-]+)\\s*$",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^-\\s+\\*\\*([^*]+)\\*\\*\\s*[:\\u2014\\-]\\s*(.+)$",
    dialect = Python
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^-\\s+\\*\\*([^*]+)\\*\\*\\s*[:\\u2014\\-]\\s*(.+)$",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^__\\S+__$", dialect = Python);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^__\\S+__$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^__.+__$", dialect = Python);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^__.+__$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^anon_\\d+_\\d+$", dialect = Python);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^anon_\\d+_\\d+$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^##\\s+Return value\\s*$", dialect = Python);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^##\\s+Return value\\s*$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^##\\s+In this category\\s*$", dialect = Python);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^##\\s+In this category\\s*$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^\\[.*?\\]", dialect = Python);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^\\[.*?\\]", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^<\\?xml.*?encoding=[\"\\']*(.+?)[\"\\'>]",
    dialect = Python
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^<\\?xml.*?encoding=[\"\\']*(.+?)[\"\\'>]",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^MODEL_FILE=\\$\\([^\\n]*?\\)\\s*&&\\s*\\{[^{}]*\\}\\s*\\|\\|\\s*\\{[^{}]*\\}\\s*&&\\s*",
    dialect = Python
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^MODEL_FILE=\\$\\([^\\n]*?\\)\\s*&&\\s*\\{[^{}]*\\}\\s*\\|\\|\\s*\\{[^{}]*\\}\\s*&&\\s*",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^name:\\s*([^#]+?)\\s*$", dialect = Python);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^name:\\s*([^#]+?)\\s*$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^ms\\.date:\\s*(.+)$", dialect = Python);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^ms\\.date:\\s*(.+)$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^\\{\\*\\s*(\\S+)\\s*(.*)\\*\\}$",
    dialect = Python
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^\\{\\*\\s*(\\S+)\\s*(.*)\\*\\}$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^\\.\\s*(\\w+)\\s*", dialect = Python);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^\\.\\s*(\\w+)\\s*", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^import time:\\s*(\\d+)\\s*\\|\\s*(\\d+)\\s*\\|(.*)$",
    dialect = Python
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^import time:\\s*(\\d+)\\s*\\|\\s*(\\d+)\\s*\\|(.*)$",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^\\[\\s*(\\w+)\\s*\\]\\s*", dialect = Python);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^\\[\\s*(\\w+)\\s*\\]\\s*", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^Invalid chain stream event format\\. Event:.*",
    dialect = Python
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "^Invalid chain stream event format\\. Event:.*",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^Exec=.*$", dialect = Python);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^Exec=.*$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^SF:.*[\\\\/]src[\\\\/]rust[\\\\/](.*)$",
    dialect = Python
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^SF:.*[\\\\/]src[\\\\/]rust[\\\\/](.*)$",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^\\+\\s*(?:async )?def (test_[A-Za-z0-9_]+)\\s*\\(",
    dialect = Python
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "^\\+\\s*(?:async )?def (test_[A-Za-z0-9_]+)\\s*\\(",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^import time:\\s*self \\[us\\]", dialect = Python);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^import time:\\s*self \\[us\\]", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^__.*__$", dialect = Python);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^__.*__$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^\\[.*\\]$", dialect = Python);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^\\[.*\\]$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^arn:aws.*:s3:[a-z0-9\\-]+:(?P<account>[0-9]{12}):accesspoint[:/](?P<name>[a-z0-9\\-]{3,50})$",
    dialect = Python
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "^arn:aws.*:s3:[a-z0-9\\-]+:(?P<account>[0-9]{12}):accesspoint[:/](?P<name>[a-z0-9\\-]{3,50})$",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "^arn:aws.*:s3-outposts:[a-z0-9\\-]+:(?P<account>[0-9]{12}):outpost/op-[a-zA-Z0-9]+/accesspoint[:/][a-z0-9\\-]{3,50}$",
    dialect = Python
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "^arn:aws.*:s3-outposts:[a-z0-9\\-]+:(?P<account>[0-9]{12}):outpost/op-[a-zA-Z0-9]+/accesspoint[:/][a-z0-9\\-]{3,50}$",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^---\\s*\\n.*?\\n---\\s*\\n", dialect = Python);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^---\\s*\\n.*?\\n---\\s*\\n", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "^@@[^@]*@@\\s*(?:async )?def (test_[A-Za-z0-9_]+)\\s*\\(",
    dialect = Python
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "^@@[^@]*@@\\s*(?:async )?def (test_[A-Za-z0-9_]+)\\s*\\(",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "^class \\w*Attention\\w*\\(nn\\.Module\\):",
    dialect = Python
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "^class \\w*Attention\\w*\\(nn\\.Module\\):",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 12908usize,
        id: "a5e8c23ee5f77284",
        pattern: "^utun\\d+$",
        engine: "Python re",
        url: "https://github.com/mitmproxy/mitmproxy/blob/2ac5b089d953585c66026a53f678270e094e48e5/mitmproxy/proxy/mode_specs.py#L317",
        dialect: "python",
        native: Some(native_count_0),
        rust: Some(rust_count_0),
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
        index: 15417usize,
        id: "227f6a458b22cc58",
        pattern: "^ACKBIG\\s+seq=(\\d+)\\s+orig=([A-Za-z0-9_\\-]+)\\s+len=(\\d+)\\s+recv_at=(\\S+)",
        engine: "Python re",
        url: "https://github.com/Nursedude/meshforge/blob/e72974227602f9dd0a4590a8f331d87c2303c631/src/lab/_lab_common.py#L89",
        dialect: "python",
        native: Some(native_count_1),
        rust: Some(rust_count_1),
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
        index: 15416usize,
        id: "6900b11eccb1af2a",
        pattern: "^PINGBIG\\s+seq=(\\d+)\\s+from=([A-Za-z0-9_\\-]+)\\s+want=(\\d+)\\s*$",
        engine: "Python re",
        url: "https://github.com/Nursedude/meshforge/blob/e72974227602f9dd0a4590a8f331d87c2303c631/src/lab/_lab_common.py#L84",
        dialect: "python",
        native: Some(native_count_2),
        rust: Some(rust_count_2),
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
        index: 15415usize,
        id: "d6328117adee1ab9",
        pattern: "^ACK\\s+seq=(\\d+)\\s+orig=([A-Za-z0-9_\\-]+)\\s+recv_at=(\\S+)\\s*$",
        engine: "Python re",
        url: "https://github.com/Nursedude/meshforge/blob/e72974227602f9dd0a4590a8f331d87c2303c631/src/lab/_lab_common.py#L56",
        dialect: "python",
        native: Some(native_count_3),
        rust: Some(rust_count_3),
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
        index: 15414usize,
        id: "ac9ff64093dd4cb7",
        pattern: "^PING\\s+seq=(\\d+)\\s+from=([A-Za-z0-9_\\-]+)\\s*$",
        engine: "Python re",
        url: "https://github.com/Nursedude/meshforge/blob/e72974227602f9dd0a4590a8f331d87c2303c631/src/lab/_lab_common.py#L53",
        dialect: "python",
        native: Some(native_count_4),
        rust: Some(rust_count_4),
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
        index: 15167usize,
        id: "3b9d2755df2fe719",
        pattern: "^-\\s+\\*\\*([^*]+)\\*\\*\\s*[:\\u2014\\-]\\s*(.+)$",
        engine: "Python re",
        url: "https://github.com/intel-retail/voice-enabled-interactions/blob/c6c7309d634c4af36f3701c7e8bc960bdfe79d04/smart-kiosk-assistant/rag-service/scripts/generate_sample_qna.py#L560",
        dialect: "python",
        native: Some(native_count_5),
        rust: Some(rust_count_5),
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
        index: 12352usize,
        id: "2cdb5ee48fa202fb",
        pattern: "^__\\S+__$",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/ext/autodoc/_dynamic/_member_finder.py#L48",
        dialect: "python",
        native: Some(native_count_6),
        rust: Some(rust_count_6),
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
        index: 12350usize,
        id: "6905b03bb2f3b2be",
        pattern: "^__.+__$",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/orm/decl_api.py#L283",
        dialect: "python",
        native: Some(native_count_7),
        rust: Some(rust_count_7),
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
        index: 15419usize,
        id: "ce3c8009345789c1",
        pattern: "^anon_\\d+_\\d+$",
        engine: "Python re",
        url: "https://github.com/jejellyroll-fr/fpdb-3/blob/c8983161552b9128c2c5ccb82cabed2bfea2e3f6/tools/cleanup_ipoker_anon_players.py#L43",
        dialect: "python",
        native: Some(native_count_8),
        rust: Some(rust_count_8),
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
        index: 15349usize,
        id: "5f882cee990674b7",
        pattern: "^##\\s+Return value\\s*$",
        engine: "Python re",
        url: "https://github.com/CSalcedoDataBI/dax-for-agents/blob/1df40774fb1814232af16338d54612ade4b09c59/skills/dax-reference/scripts/sync_query_docs.py#L538",
        dialect: "python",
        native: Some(native_count_9),
        rust: Some(rust_count_9),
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
        index: 15340usize,
        id: "ea54cb210ef52e7b",
        pattern: "^##\\s+In this category\\s*$",
        engine: "Python re",
        url: "https://github.com/CSalcedoDataBI/dax-for-agents/blob/1df40774fb1814232af16338d54612ade4b09c59/skills/dax-reference/scripts/sync_query_docs.py#L27",
        dialect: "python",
        native: Some(native_count_10),
        rust: Some(rust_count_10),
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
        index: 15075usize,
        id: "029008dfc67ee176",
        pattern: "^\\[.*?\\]",
        engine: "Python re",
        url: "https://github.com/rdkit/rdkit/blob/3efc3e36e8f8d090d113f706d6d8b97df039d899/rdkit/UnitTestLogging.py#L88",
        dialect: "python",
        native: Some(native_count_11),
        rust: Some(rust_count_11),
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
        index: 10587usize,
        id: "2c2315e0a3bdf03f",
        pattern: "^<\\?xml.*?encoding=[\"\\']*(.+?)[\"\\'>]",
        engine: "Python re",
        url: "https://github.com/psf/requests/blob/5460f467b02e49471c0fd6cfc9ca0adab6351f98/src/requests/utils.py#L538",
        dialect: "python",
        native: Some(native_count_12),
        rust: Some(rust_count_12),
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
        index: 15095usize,
        id: "fa37d5228d098094",
        pattern: "^MODEL_FILE=\\$\\([^\\n]*?\\)\\s*&&\\s*\\{[^{}]*\\}\\s*\\|\\|\\s*\\{[^{}]*\\}\\s*&&\\s*",
        engine: "Python re",
        url: "https://github.com/CedricRiedel/Odysseus1/blob/051751adcda2f5177e11ba18b32965f67933c712/routes/cookbook_helpers.py#L133",
        dialect: "python",
        native: Some(native_count_13),
        rust: Some(rust_count_13),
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
        index: 15085usize,
        id: "cf647a63b9e038dc",
        pattern: "^name:\\s*([^#]+?)\\s*$",
        engine: "Python re",
        url: "https://github.com/eliasstravik/gtm-skills/blob/b49d9c86c4b13a1f62a3a7d5e1a4736861e57150/scripts/check_repo_layout.py#L15",
        dialect: "python",
        native: Some(native_count_14),
        rust: Some(rust_count_14),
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
        index: 15345usize,
        id: "bdfbb8aca1f69766",
        pattern: "^ms\\.date:\\s*(.+)$",
        engine: "Python re",
        url: "https://github.com/CSalcedoDataBI/dax-for-agents/blob/1df40774fb1814232af16338d54612ade4b09c59/skills/dax-reference/scripts/sync_query_docs.py#L426",
        dialect: "python",
        native: Some(native_count_15),
        rust: Some(rust_count_15),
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
        index: 12326usize,
        id: "e9a77ab52a8e5801",
        pattern: "^\\{\\*\\s*(\\S+)\\s*(.*)\\*\\}$",
        engine: "Python re",
        url: "https://github.com/fastapi/fastapi/blob/9a8a13f50f710c2f31845182a277a0b6dba8e146/scripts/doc_parsing_utils.py#L4",
        dialect: "python",
        native: Some(native_count_16),
        rust: Some(rust_count_16),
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
        index: 11797usize,
        id: "1818c09b976f8f8e",
        pattern: "^\\.\\s*(\\w+)\\s*",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/distlib/compat.py#L986",
        dialect: "python",
        native: Some(native_count_17),
        rust: Some(rust_count_17),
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
        index: 12676usize,
        id: "dd9ebd749d1986be",
        pattern: "^import time:\\s*(\\d+)\\s*\\|\\s*(\\d+)\\s*\\|(.*)$",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/tools/importtime_average.py#L64",
        dialect: "python",
        native: Some(native_count_18),
        rust: Some(rust_count_18),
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
        index: 11925usize,
        id: "666bfb285b684795",
        pattern: "^\\[\\s*(\\w+)\\s*\\]\\s*",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/distlib/compat.py#L987",
        dialect: "python",
        native: Some(native_count_19),
        rust: Some(rust_count_19),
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
        index: 15399usize,
        id: "531870dbdc49002a",
        pattern: "^Invalid chain stream event format\\. Event:.*",
        engine: "Python re",
        url: "https://github.com/skywalker0803r/hummingbot/blob/96df739ab91dc5a00a77e3b63ef234658f7677a7/test/hummingbot/connector/derivative/injective_v2_perpetual/test_injective_v2_perpetual_order_book_data_source.py#L254",
        dialect: "python",
        native: Some(native_count_20),
        rust: Some(rust_count_20),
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
        index: 14986usize,
        id: "00a50d89da03892d",
        pattern: "^Exec=.*$",
        engine: "Python re",
        url: "https://github.com/BlueManCZ/hyprmod/blob/ffd47d804d8996cf3852dbb7ca1c949c424a57fb/hyprmod/install.py#L32",
        dialect: "python",
        native: Some(native_count_21),
        rust: Some(rust_count_21),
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
        index: 10843usize,
        id: "35e15af913da5ec4",
        pattern: "^SF:.*[\\\\/]src[\\\\/]rust[\\\\/](.*)$",
        engine: "Python re",
        url: "https://github.com/pyca/cryptography/blob/78e0137ec874c69d5ec86560577b0283008dd1b8/noxfile.py#L354",
        dialect: "python",
        native: Some(native_count_22),
        rust: Some(rust_count_22),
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
        index: 15116usize,
        id: "1fdb71d3ebe6fa04",
        pattern: "^\\+\\s*(?:async )?def (test_[A-Za-z0-9_]+)\\s*\\(",
        engine: "Python re",
        url: "https://github.com/OfficialAbhinavSingh/Frontier-Engineering-Challenge-2026-Abhinav/blob/600e4b9b655b6f1f143da9c74b776fd9b0e78a8b/reprobot/dataset/validate.py#L22",
        dialect: "python",
        native: Some(native_count_23),
        rust: Some(rust_count_23),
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
        index: 12677usize,
        id: "facfef3ab7118aca",
        pattern: "^import time:\\s*self \\[us\\]",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/tools/importtime_average.py#L65",
        dialect: "python",
        native: Some(native_count_24),
        rust: Some(rust_count_24),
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
        index: 12349usize,
        id: "932a4e4212c40ba7",
        pattern: "^__.*__$",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/util/langhelpers.py#L1751",
        dialect: "python",
        native: Some(native_count_25),
        rust: Some(rust_count_25),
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
        index: 11908usize,
        id: "d33196df1a9c57e9",
        pattern: "^\\[.*\\]$",
        engine: "Python re",
        url: "https://github.com/encode/httpx/blob/b5addb64f0161ff6bfe94c124ef76f6a1fba5254/httpx/_urlparse.py#L155",
        dialect: "python",
        native: Some(native_count_26),
        rust: Some(rust_count_26),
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
        index: 12383usize,
        id: "60de0f19a40820de",
        pattern: "^arn:aws.*:s3:[a-z0-9\\-]+:(?P<account>[0-9]{12}):accesspoint[:/](?P<name>[a-z0-9\\-]{3,50})$",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/customizations/s3/utils.py#L869",
        dialect: "python",
        native: Some(native_count_27),
        rust: Some(rust_count_27),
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
        index: 12382usize,
        id: "dd00edab11ab6138",
        pattern: "^arn:aws.*:s3-outposts:[a-z0-9\\-]+:(?P<account>[0-9]{12}):outpost/op-[a-zA-Z0-9]+/accesspoint[:/][a-z0-9\\-]{3,50}$",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/customizations/s3/utils.py#L873",
        dialect: "python",
        native: Some(native_count_28),
        rust: Some(rust_count_28),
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
        index: 15346usize,
        id: "483ef8d638c67154",
        pattern: "^---\\s*\\n.*?\\n---\\s*\\n",
        engine: "Python re",
        url: "https://github.com/CSalcedoDataBI/dax-for-agents/blob/1df40774fb1814232af16338d54612ade4b09c59/skills/dax-reference/scripts/sync_query_docs.py#L429",
        dialect: "python",
        native: Some(native_count_29),
        rust: Some(rust_count_29),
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
        index: 15117usize,
        id: "49de61bc1f2be641",
        pattern: "^@@[^@]*@@\\s*(?:async )?def (test_[A-Za-z0-9_]+)\\s*\\(",
        engine: "Python re",
        url: "https://github.com/OfficialAbhinavSingh/Frontier-Engineering-Challenge-2026-Abhinav/blob/600e4b9b655b6f1f143da9c74b776fd9b0e78a8b/reprobot/dataset/validate.py#L27",
        dialect: "python",
        native: Some(native_count_30),
        rust: Some(rust_count_30),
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
        index: 12419usize,
        id: "f97ee698c97fc57e",
        pattern: "^class \\w*Attention\\w*\\(nn\\.Module\\):",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/modeling_utils.py#L2008",
        dialect: "python",
        native: Some(native_count_31),
        rust: Some(rust_count_31),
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
    fn setup_native_a5e8c23ee5f77284(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A5E8C23EE5F77284,
        GROUP_NAME,
        "count_python_utun_d_a5e8c23ee5f77284"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a5e8c23ee5f77284)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a5e8c23ee5f77284)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a5e8c23ee5f77284)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a5e8c23ee5f77284)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a5e8c23ee5f77284)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a5e8c23ee5f77284)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a5e8c23ee5f77284)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a5e8c23ee5f77284)]
    #[bench::space_run(args = (8usize), setup = setup_native_a5e8c23ee5f77284)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a5e8c23ee5f77284)]
    #[bench::alternating(args = (10usize), setup = setup_native_a5e8c23ee5f77284)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a5e8c23ee5f77284)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a5e8c23ee5f77284)]
    fn native_a5e8c23ee5f77284(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a5e8c23ee5f77284"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a5e8c23ee5f77284(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A5E8C23EE5F77284,
        GROUP_NAME,
        "count_rust_utun_d_a5e8c23ee5f77284"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a5e8c23ee5f77284)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a5e8c23ee5f77284)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a5e8c23ee5f77284)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a5e8c23ee5f77284)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a5e8c23ee5f77284)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a5e8c23ee5f77284)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a5e8c23ee5f77284)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a5e8c23ee5f77284)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a5e8c23ee5f77284)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a5e8c23ee5f77284)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a5e8c23ee5f77284)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a5e8c23ee5f77284)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a5e8c23ee5f77284)]
    fn rust_a5e8c23ee5f77284(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a5e8c23ee5f77284"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a5e8c23ee5f77284(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A5E8C23EE5F77284,
        GROUP_NAME,
        "count_rust_utun_d_a5e8c23ee5f77284"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a5e8c23ee5f77284)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a5e8c23ee5f77284)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a5e8c23ee5f77284)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a5e8c23ee5f77284)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a5e8c23ee5f77284)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a5e8c23ee5f77284)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a5e8c23ee5f77284)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a5e8c23ee5f77284)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a5e8c23ee5f77284)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a5e8c23ee5f77284)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a5e8c23ee5f77284)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a5e8c23ee5f77284)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a5e8c23ee5f77284)]
    fn reference_a5e8c23ee5f77284(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a5e8c23ee5f77284"
        );
        std::hint::black_box(result)
    }
    fn setup_native_227f6a458b22cc58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_227F6A458B22CC58,
        GROUP_NAME,
        "count_python_ackbig_s_seq_d_227f6a458b22cc58"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_227f6a458b22cc58)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_227f6a458b22cc58)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_227f6a458b22cc58)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_227f6a458b22cc58)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_227f6a458b22cc58)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_227f6a458b22cc58)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_227f6a458b22cc58)]
    #[bench::zero_run(args = (7usize), setup = setup_native_227f6a458b22cc58)]
    #[bench::space_run(args = (8usize), setup = setup_native_227f6a458b22cc58)]
    #[bench::newline_run(args = (9usize), setup = setup_native_227f6a458b22cc58)]
    #[bench::alternating(args = (10usize), setup = setup_native_227f6a458b22cc58)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_227f6a458b22cc58)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_227f6a458b22cc58)]
    fn native_227f6a458b22cc58(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_227f6a458b22cc58"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_227f6a458b22cc58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_227F6A458B22CC58,
        GROUP_NAME,
        "count_rust_ackbig_s_seq_d_227f6a458b22cc58"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_227f6a458b22cc58)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_227f6a458b22cc58)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_227f6a458b22cc58)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_227f6a458b22cc58)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_227f6a458b22cc58)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_227f6a458b22cc58)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_227f6a458b22cc58)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_227f6a458b22cc58)]
    #[bench::space_run(args = (8usize), setup = setup_rust_227f6a458b22cc58)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_227f6a458b22cc58)]
    #[bench::alternating(args = (10usize), setup = setup_rust_227f6a458b22cc58)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_227f6a458b22cc58)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_227f6a458b22cc58)]
    fn rust_227f6a458b22cc58(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_227f6a458b22cc58"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_227f6a458b22cc58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_227F6A458B22CC58,
        GROUP_NAME,
        "count_rust_ackbig_s_seq_d_227f6a458b22cc58"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_227f6a458b22cc58)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_227f6a458b22cc58)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_227f6a458b22cc58)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_227f6a458b22cc58)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_227f6a458b22cc58)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_227f6a458b22cc58)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_227f6a458b22cc58)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_227f6a458b22cc58)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_227f6a458b22cc58)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_227f6a458b22cc58)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_227f6a458b22cc58)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_227f6a458b22cc58)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_227f6a458b22cc58)]
    fn reference_227f6a458b22cc58(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_227f6a458b22cc58"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6900b11eccb1af2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6900B11ECCB1AF2A,
        GROUP_NAME,
        "count_python_pingbig_s_seq_d_6900b11eccb1af2a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6900b11eccb1af2a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6900b11eccb1af2a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6900b11eccb1af2a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6900b11eccb1af2a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6900b11eccb1af2a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6900b11eccb1af2a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6900b11eccb1af2a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6900b11eccb1af2a)]
    #[bench::space_run(args = (8usize), setup = setup_native_6900b11eccb1af2a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6900b11eccb1af2a)]
    #[bench::alternating(args = (10usize), setup = setup_native_6900b11eccb1af2a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6900b11eccb1af2a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6900b11eccb1af2a)]
    fn native_6900b11eccb1af2a(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6900b11eccb1af2a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6900b11eccb1af2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6900B11ECCB1AF2A,
        GROUP_NAME,
        "count_rust_pingbig_s_seq_d_6900b11eccb1af2a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6900b11eccb1af2a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6900b11eccb1af2a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6900b11eccb1af2a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6900b11eccb1af2a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6900b11eccb1af2a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6900b11eccb1af2a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6900b11eccb1af2a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6900b11eccb1af2a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6900b11eccb1af2a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6900b11eccb1af2a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6900b11eccb1af2a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6900b11eccb1af2a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6900b11eccb1af2a)]
    fn rust_6900b11eccb1af2a(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6900b11eccb1af2a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6900b11eccb1af2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6900B11ECCB1AF2A,
        GROUP_NAME,
        "count_rust_pingbig_s_seq_d_6900b11eccb1af2a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6900b11eccb1af2a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6900b11eccb1af2a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6900b11eccb1af2a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6900b11eccb1af2a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6900b11eccb1af2a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6900b11eccb1af2a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6900b11eccb1af2a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6900b11eccb1af2a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6900b11eccb1af2a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6900b11eccb1af2a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6900b11eccb1af2a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6900b11eccb1af2a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6900b11eccb1af2a)]
    fn reference_6900b11eccb1af2a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6900b11eccb1af2a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d6328117adee1ab9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D6328117ADEE1AB9,
        GROUP_NAME,
        "count_python_ack_s_seq_d_d6328117adee1ab9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d6328117adee1ab9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d6328117adee1ab9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d6328117adee1ab9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d6328117adee1ab9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d6328117adee1ab9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d6328117adee1ab9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d6328117adee1ab9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d6328117adee1ab9)]
    #[bench::space_run(args = (8usize), setup = setup_native_d6328117adee1ab9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d6328117adee1ab9)]
    #[bench::alternating(args = (10usize), setup = setup_native_d6328117adee1ab9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d6328117adee1ab9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d6328117adee1ab9)]
    fn native_d6328117adee1ab9(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d6328117adee1ab9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d6328117adee1ab9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D6328117ADEE1AB9,
        GROUP_NAME,
        "count_rust_ack_s_seq_d_d6328117adee1ab9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d6328117adee1ab9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d6328117adee1ab9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d6328117adee1ab9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d6328117adee1ab9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d6328117adee1ab9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d6328117adee1ab9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d6328117adee1ab9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d6328117adee1ab9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d6328117adee1ab9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d6328117adee1ab9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d6328117adee1ab9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d6328117adee1ab9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d6328117adee1ab9)]
    fn rust_d6328117adee1ab9(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d6328117adee1ab9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d6328117adee1ab9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D6328117ADEE1AB9,
        GROUP_NAME,
        "count_rust_ack_s_seq_d_d6328117adee1ab9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d6328117adee1ab9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d6328117adee1ab9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d6328117adee1ab9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d6328117adee1ab9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d6328117adee1ab9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d6328117adee1ab9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d6328117adee1ab9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d6328117adee1ab9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d6328117adee1ab9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d6328117adee1ab9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d6328117adee1ab9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d6328117adee1ab9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d6328117adee1ab9)]
    fn reference_d6328117adee1ab9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d6328117adee1ab9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ac9ff64093dd4cb7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AC9FF64093DD4CB7,
        GROUP_NAME,
        "count_python_ping_s_seq_d_ac9ff64093dd4cb7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ac9ff64093dd4cb7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ac9ff64093dd4cb7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ac9ff64093dd4cb7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ac9ff64093dd4cb7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ac9ff64093dd4cb7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ac9ff64093dd4cb7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ac9ff64093dd4cb7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ac9ff64093dd4cb7)]
    #[bench::space_run(args = (8usize), setup = setup_native_ac9ff64093dd4cb7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ac9ff64093dd4cb7)]
    #[bench::alternating(args = (10usize), setup = setup_native_ac9ff64093dd4cb7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ac9ff64093dd4cb7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ac9ff64093dd4cb7)]
    fn native_ac9ff64093dd4cb7(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ac9ff64093dd4cb7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ac9ff64093dd4cb7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AC9FF64093DD4CB7,
        GROUP_NAME,
        "count_rust_ping_s_seq_d_ac9ff64093dd4cb7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ac9ff64093dd4cb7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ac9ff64093dd4cb7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ac9ff64093dd4cb7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ac9ff64093dd4cb7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ac9ff64093dd4cb7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ac9ff64093dd4cb7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ac9ff64093dd4cb7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ac9ff64093dd4cb7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ac9ff64093dd4cb7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ac9ff64093dd4cb7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ac9ff64093dd4cb7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ac9ff64093dd4cb7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ac9ff64093dd4cb7)]
    fn rust_ac9ff64093dd4cb7(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ac9ff64093dd4cb7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ac9ff64093dd4cb7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AC9FF64093DD4CB7,
        GROUP_NAME,
        "count_rust_ping_s_seq_d_ac9ff64093dd4cb7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ac9ff64093dd4cb7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ac9ff64093dd4cb7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ac9ff64093dd4cb7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ac9ff64093dd4cb7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ac9ff64093dd4cb7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ac9ff64093dd4cb7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ac9ff64093dd4cb7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ac9ff64093dd4cb7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ac9ff64093dd4cb7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ac9ff64093dd4cb7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ac9ff64093dd4cb7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ac9ff64093dd4cb7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ac9ff64093dd4cb7)]
    fn reference_ac9ff64093dd4cb7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ac9ff64093dd4cb7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3b9d2755df2fe719(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3B9D2755DF2FE719,
        GROUP_NAME,
        "count_python_s_s_u2014_s_3b9d2755df2fe719"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3b9d2755df2fe719)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3b9d2755df2fe719)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3b9d2755df2fe719)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3b9d2755df2fe719)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3b9d2755df2fe719)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3b9d2755df2fe719)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3b9d2755df2fe719)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3b9d2755df2fe719)]
    #[bench::space_run(args = (8usize), setup = setup_native_3b9d2755df2fe719)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3b9d2755df2fe719)]
    #[bench::alternating(args = (10usize), setup = setup_native_3b9d2755df2fe719)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3b9d2755df2fe719)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3b9d2755df2fe719)]
    fn native_3b9d2755df2fe719(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3b9d2755df2fe719"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3b9d2755df2fe719(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3B9D2755DF2FE719,
        GROUP_NAME,
        "count_rust_s_s_u2014_s_3b9d2755df2fe719"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3b9d2755df2fe719)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3b9d2755df2fe719)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3b9d2755df2fe719)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3b9d2755df2fe719)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3b9d2755df2fe719)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3b9d2755df2fe719)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3b9d2755df2fe719)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3b9d2755df2fe719)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3b9d2755df2fe719)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3b9d2755df2fe719)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3b9d2755df2fe719)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3b9d2755df2fe719)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3b9d2755df2fe719)]
    fn rust_3b9d2755df2fe719(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3b9d2755df2fe719"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3b9d2755df2fe719(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3B9D2755DF2FE719,
        GROUP_NAME,
        "count_rust_s_s_u2014_s_3b9d2755df2fe719"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3b9d2755df2fe719)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3b9d2755df2fe719)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3b9d2755df2fe719)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3b9d2755df2fe719)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3b9d2755df2fe719)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3b9d2755df2fe719)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3b9d2755df2fe719)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3b9d2755df2fe719)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3b9d2755df2fe719)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3b9d2755df2fe719)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3b9d2755df2fe719)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3b9d2755df2fe719)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3b9d2755df2fe719)]
    fn reference_3b9d2755df2fe719(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3b9d2755df2fe719"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2cdb5ee48fa202fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_2CDB5EE48FA202FB, GROUP_NAME, "count_python_s_2cdb5ee48fa202fb")]
    #[bench::empty(args = (0usize), setup = setup_native_2cdb5ee48fa202fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2cdb5ee48fa202fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2cdb5ee48fa202fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2cdb5ee48fa202fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2cdb5ee48fa202fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2cdb5ee48fa202fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2cdb5ee48fa202fb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2cdb5ee48fa202fb)]
    #[bench::space_run(args = (8usize), setup = setup_native_2cdb5ee48fa202fb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2cdb5ee48fa202fb)]
    #[bench::alternating(args = (10usize), setup = setup_native_2cdb5ee48fa202fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2cdb5ee48fa202fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2cdb5ee48fa202fb)]
    fn native_2cdb5ee48fa202fb(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2cdb5ee48fa202fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2cdb5ee48fa202fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2CDB5EE48FA202FB, GROUP_NAME, "count_rust_s_2cdb5ee48fa202fb")]
    #[bench::empty(args = (0usize), setup = setup_rust_2cdb5ee48fa202fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2cdb5ee48fa202fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2cdb5ee48fa202fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2cdb5ee48fa202fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2cdb5ee48fa202fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2cdb5ee48fa202fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2cdb5ee48fa202fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2cdb5ee48fa202fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2cdb5ee48fa202fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2cdb5ee48fa202fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2cdb5ee48fa202fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2cdb5ee48fa202fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2cdb5ee48fa202fb)]
    fn rust_2cdb5ee48fa202fb(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2cdb5ee48fa202fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2cdb5ee48fa202fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2CDB5EE48FA202FB,
        GROUP_NAME,
        "count_rust_s_2cdb5ee48fa202fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2cdb5ee48fa202fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2cdb5ee48fa202fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2cdb5ee48fa202fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2cdb5ee48fa202fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2cdb5ee48fa202fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2cdb5ee48fa202fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2cdb5ee48fa202fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2cdb5ee48fa202fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2cdb5ee48fa202fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2cdb5ee48fa202fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2cdb5ee48fa202fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2cdb5ee48fa202fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2cdb5ee48fa202fb)]
    fn reference_2cdb5ee48fa202fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2cdb5ee48fa202fb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6905b03bb2f3b2be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6905B03BB2F3B2BE,
        GROUP_NAME,
        "count_python_pattern_6905b03bb2f3b2be"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6905b03bb2f3b2be)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6905b03bb2f3b2be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6905b03bb2f3b2be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6905b03bb2f3b2be)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6905b03bb2f3b2be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6905b03bb2f3b2be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6905b03bb2f3b2be)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6905b03bb2f3b2be)]
    #[bench::space_run(args = (8usize), setup = setup_native_6905b03bb2f3b2be)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6905b03bb2f3b2be)]
    #[bench::alternating(args = (10usize), setup = setup_native_6905b03bb2f3b2be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6905b03bb2f3b2be)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6905b03bb2f3b2be)]
    fn native_6905b03bb2f3b2be(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6905b03bb2f3b2be"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6905b03bb2f3b2be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6905B03BB2F3B2BE,
        GROUP_NAME,
        "count_rust_pattern_6905b03bb2f3b2be"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6905b03bb2f3b2be)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6905b03bb2f3b2be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6905b03bb2f3b2be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6905b03bb2f3b2be)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6905b03bb2f3b2be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6905b03bb2f3b2be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6905b03bb2f3b2be)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6905b03bb2f3b2be)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6905b03bb2f3b2be)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6905b03bb2f3b2be)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6905b03bb2f3b2be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6905b03bb2f3b2be)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6905b03bb2f3b2be)]
    fn rust_6905b03bb2f3b2be(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6905b03bb2f3b2be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6905b03bb2f3b2be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6905B03BB2F3B2BE,
        GROUP_NAME,
        "count_rust_pattern_6905b03bb2f3b2be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6905b03bb2f3b2be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6905b03bb2f3b2be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6905b03bb2f3b2be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6905b03bb2f3b2be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6905b03bb2f3b2be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6905b03bb2f3b2be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6905b03bb2f3b2be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6905b03bb2f3b2be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6905b03bb2f3b2be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6905b03bb2f3b2be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6905b03bb2f3b2be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6905b03bb2f3b2be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6905b03bb2f3b2be)]
    fn reference_6905b03bb2f3b2be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6905b03bb2f3b2be"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ce3c8009345789c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CE3C8009345789C1,
        GROUP_NAME,
        "count_python_anon_d_d_ce3c8009345789c1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ce3c8009345789c1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ce3c8009345789c1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ce3c8009345789c1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ce3c8009345789c1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ce3c8009345789c1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ce3c8009345789c1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ce3c8009345789c1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ce3c8009345789c1)]
    #[bench::space_run(args = (8usize), setup = setup_native_ce3c8009345789c1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ce3c8009345789c1)]
    #[bench::alternating(args = (10usize), setup = setup_native_ce3c8009345789c1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ce3c8009345789c1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ce3c8009345789c1)]
    fn native_ce3c8009345789c1(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ce3c8009345789c1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ce3c8009345789c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CE3C8009345789C1,
        GROUP_NAME,
        "count_rust_anon_d_d_ce3c8009345789c1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ce3c8009345789c1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ce3c8009345789c1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ce3c8009345789c1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ce3c8009345789c1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ce3c8009345789c1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ce3c8009345789c1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ce3c8009345789c1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ce3c8009345789c1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ce3c8009345789c1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ce3c8009345789c1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ce3c8009345789c1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ce3c8009345789c1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ce3c8009345789c1)]
    fn rust_ce3c8009345789c1(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ce3c8009345789c1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ce3c8009345789c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CE3C8009345789C1,
        GROUP_NAME,
        "count_rust_anon_d_d_ce3c8009345789c1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ce3c8009345789c1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ce3c8009345789c1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ce3c8009345789c1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ce3c8009345789c1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ce3c8009345789c1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ce3c8009345789c1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ce3c8009345789c1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ce3c8009345789c1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ce3c8009345789c1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ce3c8009345789c1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ce3c8009345789c1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ce3c8009345789c1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ce3c8009345789c1)]
    fn reference_ce3c8009345789c1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ce3c8009345789c1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5f882cee990674b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5F882CEE990674B7,
        GROUP_NAME,
        "count_python_s_return_value_s_5f882cee990674b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5f882cee990674b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5f882cee990674b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5f882cee990674b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5f882cee990674b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5f882cee990674b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5f882cee990674b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5f882cee990674b7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5f882cee990674b7)]
    #[bench::space_run(args = (8usize), setup = setup_native_5f882cee990674b7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5f882cee990674b7)]
    #[bench::alternating(args = (10usize), setup = setup_native_5f882cee990674b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5f882cee990674b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5f882cee990674b7)]
    fn native_5f882cee990674b7(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5f882cee990674b7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5f882cee990674b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5F882CEE990674B7,
        GROUP_NAME,
        "count_rust_s_return_value_s_5f882cee990674b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5f882cee990674b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5f882cee990674b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5f882cee990674b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5f882cee990674b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5f882cee990674b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5f882cee990674b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5f882cee990674b7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5f882cee990674b7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5f882cee990674b7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5f882cee990674b7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5f882cee990674b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5f882cee990674b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5f882cee990674b7)]
    fn rust_5f882cee990674b7(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5f882cee990674b7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5f882cee990674b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5F882CEE990674B7,
        GROUP_NAME,
        "count_rust_s_return_value_s_5f882cee990674b7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5f882cee990674b7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5f882cee990674b7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5f882cee990674b7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5f882cee990674b7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5f882cee990674b7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5f882cee990674b7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5f882cee990674b7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5f882cee990674b7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5f882cee990674b7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5f882cee990674b7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5f882cee990674b7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5f882cee990674b7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5f882cee990674b7)]
    fn reference_5f882cee990674b7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5f882cee990674b7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ea54cb210ef52e7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EA54CB210EF52E7B,
        GROUP_NAME,
        "count_python_s_in_this_category_ea54cb210ef52e7b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ea54cb210ef52e7b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ea54cb210ef52e7b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ea54cb210ef52e7b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ea54cb210ef52e7b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ea54cb210ef52e7b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ea54cb210ef52e7b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ea54cb210ef52e7b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ea54cb210ef52e7b)]
    #[bench::space_run(args = (8usize), setup = setup_native_ea54cb210ef52e7b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ea54cb210ef52e7b)]
    #[bench::alternating(args = (10usize), setup = setup_native_ea54cb210ef52e7b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ea54cb210ef52e7b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ea54cb210ef52e7b)]
    fn native_ea54cb210ef52e7b(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ea54cb210ef52e7b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ea54cb210ef52e7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EA54CB210EF52E7B,
        GROUP_NAME,
        "count_rust_s_in_this_category_ea54cb210ef52e7b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ea54cb210ef52e7b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ea54cb210ef52e7b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ea54cb210ef52e7b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ea54cb210ef52e7b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ea54cb210ef52e7b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ea54cb210ef52e7b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ea54cb210ef52e7b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ea54cb210ef52e7b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ea54cb210ef52e7b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ea54cb210ef52e7b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ea54cb210ef52e7b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ea54cb210ef52e7b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ea54cb210ef52e7b)]
    fn rust_ea54cb210ef52e7b(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ea54cb210ef52e7b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ea54cb210ef52e7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EA54CB210EF52E7B,
        GROUP_NAME,
        "count_rust_s_in_this_category_ea54cb210ef52e7b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ea54cb210ef52e7b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ea54cb210ef52e7b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ea54cb210ef52e7b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ea54cb210ef52e7b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ea54cb210ef52e7b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ea54cb210ef52e7b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ea54cb210ef52e7b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ea54cb210ef52e7b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ea54cb210ef52e7b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ea54cb210ef52e7b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ea54cb210ef52e7b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ea54cb210ef52e7b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ea54cb210ef52e7b)]
    fn reference_ea54cb210ef52e7b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ea54cb210ef52e7b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_029008dfc67ee176(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_029008DFC67EE176,
        GROUP_NAME,
        "count_rust_pattern_029008dfc67ee176"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_029008dfc67ee176)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_029008dfc67ee176)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_029008dfc67ee176)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_029008dfc67ee176)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_029008dfc67ee176)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_029008dfc67ee176)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_029008dfc67ee176)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_029008dfc67ee176)]
    #[bench::space_run(args = (8usize), setup = setup_rust_029008dfc67ee176)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_029008dfc67ee176)]
    #[bench::alternating(args = (10usize), setup = setup_rust_029008dfc67ee176)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_029008dfc67ee176)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_029008dfc67ee176)]
    fn rust_029008dfc67ee176(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_029008dfc67ee176"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_029008dfc67ee176(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_029008DFC67EE176,
        GROUP_NAME,
        "count_rust_pattern_029008dfc67ee176"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_029008dfc67ee176)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_029008dfc67ee176)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_029008dfc67ee176)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_029008dfc67ee176)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_029008dfc67ee176)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_029008dfc67ee176)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_029008dfc67ee176)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_029008dfc67ee176)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_029008dfc67ee176)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_029008dfc67ee176)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_029008dfc67ee176)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_029008dfc67ee176)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_029008dfc67ee176)]
    fn reference_029008dfc67ee176(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_029008dfc67ee176"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2c2315e0a3bdf03f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2C2315E0A3BDF03F,
        GROUP_NAME,
        "count_python_xml_encoding_2c2315e0a3bdf03f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2c2315e0a3bdf03f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2c2315e0a3bdf03f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2c2315e0a3bdf03f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2c2315e0a3bdf03f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2c2315e0a3bdf03f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2c2315e0a3bdf03f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2c2315e0a3bdf03f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2c2315e0a3bdf03f)]
    #[bench::space_run(args = (8usize), setup = setup_native_2c2315e0a3bdf03f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2c2315e0a3bdf03f)]
    #[bench::alternating(args = (10usize), setup = setup_native_2c2315e0a3bdf03f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2c2315e0a3bdf03f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2c2315e0a3bdf03f)]
    fn native_2c2315e0a3bdf03f(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2c2315e0a3bdf03f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2c2315e0a3bdf03f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2C2315E0A3BDF03F,
        GROUP_NAME,
        "count_rust_xml_encoding_2c2315e0a3bdf03f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2c2315e0a3bdf03f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2c2315e0a3bdf03f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2c2315e0a3bdf03f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2c2315e0a3bdf03f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2c2315e0a3bdf03f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2c2315e0a3bdf03f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2c2315e0a3bdf03f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2c2315e0a3bdf03f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2c2315e0a3bdf03f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2c2315e0a3bdf03f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2c2315e0a3bdf03f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2c2315e0a3bdf03f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2c2315e0a3bdf03f)]
    fn rust_2c2315e0a3bdf03f(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2c2315e0a3bdf03f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2c2315e0a3bdf03f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2C2315E0A3BDF03F,
        GROUP_NAME,
        "count_rust_xml_encoding_2c2315e0a3bdf03f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2c2315e0a3bdf03f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2c2315e0a3bdf03f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2c2315e0a3bdf03f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2c2315e0a3bdf03f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2c2315e0a3bdf03f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2c2315e0a3bdf03f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2c2315e0a3bdf03f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2c2315e0a3bdf03f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2c2315e0a3bdf03f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2c2315e0a3bdf03f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2c2315e0a3bdf03f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2c2315e0a3bdf03f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2c2315e0a3bdf03f)]
    fn reference_2c2315e0a3bdf03f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2c2315e0a3bdf03f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fa37d5228d098094(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FA37D5228D098094,
        GROUP_NAME,
        "count_python_model_file_n_s_fa37d5228d098094"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fa37d5228d098094)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fa37d5228d098094)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fa37d5228d098094)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fa37d5228d098094)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fa37d5228d098094)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fa37d5228d098094)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fa37d5228d098094)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fa37d5228d098094)]
    #[bench::space_run(args = (8usize), setup = setup_native_fa37d5228d098094)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fa37d5228d098094)]
    #[bench::alternating(args = (10usize), setup = setup_native_fa37d5228d098094)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fa37d5228d098094)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fa37d5228d098094)]
    fn native_fa37d5228d098094(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fa37d5228d098094"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fa37d5228d098094(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FA37D5228D098094,
        GROUP_NAME,
        "count_rust_model_file_n_s_fa37d5228d098094"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fa37d5228d098094)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fa37d5228d098094)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fa37d5228d098094)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fa37d5228d098094)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fa37d5228d098094)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fa37d5228d098094)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fa37d5228d098094)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fa37d5228d098094)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fa37d5228d098094)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fa37d5228d098094)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fa37d5228d098094)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fa37d5228d098094)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fa37d5228d098094)]
    fn rust_fa37d5228d098094(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fa37d5228d098094"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fa37d5228d098094(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FA37D5228D098094,
        GROUP_NAME,
        "count_rust_model_file_n_s_fa37d5228d098094"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fa37d5228d098094)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fa37d5228d098094)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fa37d5228d098094)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fa37d5228d098094)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fa37d5228d098094)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fa37d5228d098094)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fa37d5228d098094)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fa37d5228d098094)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fa37d5228d098094)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fa37d5228d098094)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fa37d5228d098094)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fa37d5228d098094)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fa37d5228d098094)]
    fn reference_fa37d5228d098094(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fa37d5228d098094"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cf647a63b9e038dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CF647A63B9E038DC,
        GROUP_NAME,
        "count_python_name_s_s_cf647a63b9e038dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cf647a63b9e038dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cf647a63b9e038dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cf647a63b9e038dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cf647a63b9e038dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cf647a63b9e038dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cf647a63b9e038dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cf647a63b9e038dc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cf647a63b9e038dc)]
    #[bench::space_run(args = (8usize), setup = setup_native_cf647a63b9e038dc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cf647a63b9e038dc)]
    #[bench::alternating(args = (10usize), setup = setup_native_cf647a63b9e038dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cf647a63b9e038dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cf647a63b9e038dc)]
    fn native_cf647a63b9e038dc(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cf647a63b9e038dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf647a63b9e038dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CF647A63B9E038DC,
        GROUP_NAME,
        "count_rust_name_s_s_cf647a63b9e038dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cf647a63b9e038dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf647a63b9e038dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf647a63b9e038dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf647a63b9e038dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf647a63b9e038dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf647a63b9e038dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf647a63b9e038dc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf647a63b9e038dc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf647a63b9e038dc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf647a63b9e038dc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf647a63b9e038dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf647a63b9e038dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf647a63b9e038dc)]
    fn rust_cf647a63b9e038dc(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf647a63b9e038dc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf647a63b9e038dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF647A63B9E038DC,
        GROUP_NAME,
        "count_rust_name_s_s_cf647a63b9e038dc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf647a63b9e038dc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf647a63b9e038dc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf647a63b9e038dc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf647a63b9e038dc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf647a63b9e038dc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf647a63b9e038dc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf647a63b9e038dc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf647a63b9e038dc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf647a63b9e038dc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf647a63b9e038dc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf647a63b9e038dc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf647a63b9e038dc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf647a63b9e038dc)]
    fn reference_cf647a63b9e038dc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf647a63b9e038dc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bdfbb8aca1f69766(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BDFBB8ACA1F69766,
        GROUP_NAME,
        "count_python_ms_date_s_bdfbb8aca1f69766"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bdfbb8aca1f69766)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bdfbb8aca1f69766)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bdfbb8aca1f69766)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bdfbb8aca1f69766)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bdfbb8aca1f69766)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bdfbb8aca1f69766)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bdfbb8aca1f69766)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bdfbb8aca1f69766)]
    #[bench::space_run(args = (8usize), setup = setup_native_bdfbb8aca1f69766)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bdfbb8aca1f69766)]
    #[bench::alternating(args = (10usize), setup = setup_native_bdfbb8aca1f69766)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bdfbb8aca1f69766)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bdfbb8aca1f69766)]
    fn native_bdfbb8aca1f69766(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bdfbb8aca1f69766"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bdfbb8aca1f69766(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BDFBB8ACA1F69766,
        GROUP_NAME,
        "count_rust_ms_date_s_bdfbb8aca1f69766"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bdfbb8aca1f69766)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bdfbb8aca1f69766)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bdfbb8aca1f69766)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bdfbb8aca1f69766)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bdfbb8aca1f69766)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bdfbb8aca1f69766)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bdfbb8aca1f69766)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bdfbb8aca1f69766)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bdfbb8aca1f69766)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bdfbb8aca1f69766)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bdfbb8aca1f69766)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bdfbb8aca1f69766)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bdfbb8aca1f69766)]
    fn rust_bdfbb8aca1f69766(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bdfbb8aca1f69766"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bdfbb8aca1f69766(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BDFBB8ACA1F69766,
        GROUP_NAME,
        "count_rust_ms_date_s_bdfbb8aca1f69766"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bdfbb8aca1f69766)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bdfbb8aca1f69766)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bdfbb8aca1f69766)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bdfbb8aca1f69766)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bdfbb8aca1f69766)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bdfbb8aca1f69766)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bdfbb8aca1f69766)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bdfbb8aca1f69766)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bdfbb8aca1f69766)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bdfbb8aca1f69766)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bdfbb8aca1f69766)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bdfbb8aca1f69766)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bdfbb8aca1f69766)]
    fn reference_bdfbb8aca1f69766(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bdfbb8aca1f69766"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e9a77ab52a8e5801(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E9A77AB52A8E5801,
        GROUP_NAME,
        "count_python_s_s_s_e9a77ab52a8e5801"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e9a77ab52a8e5801)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e9a77ab52a8e5801)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e9a77ab52a8e5801)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e9a77ab52a8e5801)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e9a77ab52a8e5801)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e9a77ab52a8e5801)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e9a77ab52a8e5801)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e9a77ab52a8e5801)]
    #[bench::space_run(args = (8usize), setup = setup_native_e9a77ab52a8e5801)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e9a77ab52a8e5801)]
    #[bench::alternating(args = (10usize), setup = setup_native_e9a77ab52a8e5801)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e9a77ab52a8e5801)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e9a77ab52a8e5801)]
    fn native_e9a77ab52a8e5801(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e9a77ab52a8e5801"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e9a77ab52a8e5801(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E9A77AB52A8E5801, GROUP_NAME, "count_rust_s_s_s_e9a77ab52a8e5801")]
    #[bench::empty(args = (0usize), setup = setup_rust_e9a77ab52a8e5801)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e9a77ab52a8e5801)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e9a77ab52a8e5801)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e9a77ab52a8e5801)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e9a77ab52a8e5801)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e9a77ab52a8e5801)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e9a77ab52a8e5801)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e9a77ab52a8e5801)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e9a77ab52a8e5801)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e9a77ab52a8e5801)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e9a77ab52a8e5801)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e9a77ab52a8e5801)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e9a77ab52a8e5801)]
    fn rust_e9a77ab52a8e5801(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e9a77ab52a8e5801"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e9a77ab52a8e5801(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E9A77AB52A8E5801,
        GROUP_NAME,
        "count_rust_s_s_s_e9a77ab52a8e5801"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e9a77ab52a8e5801)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e9a77ab52a8e5801)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e9a77ab52a8e5801)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e9a77ab52a8e5801)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e9a77ab52a8e5801)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e9a77ab52a8e5801)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e9a77ab52a8e5801)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e9a77ab52a8e5801)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e9a77ab52a8e5801)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e9a77ab52a8e5801)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e9a77ab52a8e5801)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e9a77ab52a8e5801)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e9a77ab52a8e5801)]
    fn reference_e9a77ab52a8e5801(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e9a77ab52a8e5801"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1818c09b976f8f8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1818C09B976F8F8E,
        GROUP_NAME,
        "count_python_s_w_s_1818c09b976f8f8e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1818c09b976f8f8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1818c09b976f8f8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1818c09b976f8f8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1818c09b976f8f8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1818c09b976f8f8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1818c09b976f8f8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1818c09b976f8f8e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1818c09b976f8f8e)]
    #[bench::space_run(args = (8usize), setup = setup_native_1818c09b976f8f8e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1818c09b976f8f8e)]
    #[bench::alternating(args = (10usize), setup = setup_native_1818c09b976f8f8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1818c09b976f8f8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1818c09b976f8f8e)]
    fn native_1818c09b976f8f8e(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1818c09b976f8f8e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1818c09b976f8f8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1818C09B976F8F8E, GROUP_NAME, "count_rust_s_w_s_1818c09b976f8f8e")]
    #[bench::empty(args = (0usize), setup = setup_rust_1818c09b976f8f8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1818c09b976f8f8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1818c09b976f8f8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1818c09b976f8f8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1818c09b976f8f8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1818c09b976f8f8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1818c09b976f8f8e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1818c09b976f8f8e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1818c09b976f8f8e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1818c09b976f8f8e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1818c09b976f8f8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1818c09b976f8f8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1818c09b976f8f8e)]
    fn rust_1818c09b976f8f8e(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1818c09b976f8f8e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1818c09b976f8f8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1818C09B976F8F8E,
        GROUP_NAME,
        "count_rust_s_w_s_1818c09b976f8f8e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1818c09b976f8f8e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1818c09b976f8f8e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1818c09b976f8f8e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1818c09b976f8f8e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1818c09b976f8f8e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1818c09b976f8f8e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1818c09b976f8f8e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1818c09b976f8f8e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1818c09b976f8f8e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1818c09b976f8f8e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1818c09b976f8f8e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1818c09b976f8f8e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1818c09b976f8f8e)]
    fn reference_1818c09b976f8f8e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1818c09b976f8f8e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dd9ebd749d1986be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DD9EBD749D1986BE,
        GROUP_NAME,
        "count_python_import_time_s_d_dd9ebd749d1986be"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dd9ebd749d1986be)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dd9ebd749d1986be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dd9ebd749d1986be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dd9ebd749d1986be)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dd9ebd749d1986be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dd9ebd749d1986be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dd9ebd749d1986be)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dd9ebd749d1986be)]
    #[bench::space_run(args = (8usize), setup = setup_native_dd9ebd749d1986be)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dd9ebd749d1986be)]
    #[bench::alternating(args = (10usize), setup = setup_native_dd9ebd749d1986be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dd9ebd749d1986be)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dd9ebd749d1986be)]
    fn native_dd9ebd749d1986be(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dd9ebd749d1986be"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dd9ebd749d1986be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DD9EBD749D1986BE,
        GROUP_NAME,
        "count_rust_import_time_s_d_dd9ebd749d1986be"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dd9ebd749d1986be)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dd9ebd749d1986be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dd9ebd749d1986be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dd9ebd749d1986be)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dd9ebd749d1986be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dd9ebd749d1986be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dd9ebd749d1986be)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dd9ebd749d1986be)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dd9ebd749d1986be)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dd9ebd749d1986be)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dd9ebd749d1986be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dd9ebd749d1986be)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dd9ebd749d1986be)]
    fn rust_dd9ebd749d1986be(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dd9ebd749d1986be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dd9ebd749d1986be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DD9EBD749D1986BE,
        GROUP_NAME,
        "count_rust_import_time_s_d_dd9ebd749d1986be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dd9ebd749d1986be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dd9ebd749d1986be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dd9ebd749d1986be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dd9ebd749d1986be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dd9ebd749d1986be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dd9ebd749d1986be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dd9ebd749d1986be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dd9ebd749d1986be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dd9ebd749d1986be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dd9ebd749d1986be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dd9ebd749d1986be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dd9ebd749d1986be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dd9ebd749d1986be)]
    fn reference_dd9ebd749d1986be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dd9ebd749d1986be"
        );
        std::hint::black_box(result)
    }
    fn setup_native_666bfb285b684795(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_666BFB285B684795,
        GROUP_NAME,
        "count_python_s_w_s_s_666bfb285b684795"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_666bfb285b684795)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_666bfb285b684795)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_666bfb285b684795)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_666bfb285b684795)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_666bfb285b684795)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_666bfb285b684795)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_666bfb285b684795)]
    #[bench::zero_run(args = (7usize), setup = setup_native_666bfb285b684795)]
    #[bench::space_run(args = (8usize), setup = setup_native_666bfb285b684795)]
    #[bench::newline_run(args = (9usize), setup = setup_native_666bfb285b684795)]
    #[bench::alternating(args = (10usize), setup = setup_native_666bfb285b684795)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_666bfb285b684795)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_666bfb285b684795)]
    fn native_666bfb285b684795(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_666bfb285b684795"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_666bfb285b684795(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_666BFB285B684795,
        GROUP_NAME,
        "count_rust_s_w_s_s_666bfb285b684795"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_666bfb285b684795)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_666bfb285b684795)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_666bfb285b684795)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_666bfb285b684795)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_666bfb285b684795)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_666bfb285b684795)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_666bfb285b684795)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_666bfb285b684795)]
    #[bench::space_run(args = (8usize), setup = setup_rust_666bfb285b684795)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_666bfb285b684795)]
    #[bench::alternating(args = (10usize), setup = setup_rust_666bfb285b684795)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_666bfb285b684795)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_666bfb285b684795)]
    fn rust_666bfb285b684795(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_666bfb285b684795"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_666bfb285b684795(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_666BFB285B684795,
        GROUP_NAME,
        "count_rust_s_w_s_s_666bfb285b684795"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_666bfb285b684795)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_666bfb285b684795)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_666bfb285b684795)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_666bfb285b684795)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_666bfb285b684795)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_666bfb285b684795)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_666bfb285b684795)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_666bfb285b684795)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_666bfb285b684795)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_666bfb285b684795)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_666bfb285b684795)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_666bfb285b684795)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_666bfb285b684795)]
    fn reference_666bfb285b684795(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_666bfb285b684795"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_531870dbdc49002a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_531870DBDC49002A,
        GROUP_NAME,
        "count_rust_invalid_chain_stream_event_531870dbdc49002a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_531870dbdc49002a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_531870dbdc49002a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_531870dbdc49002a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_531870dbdc49002a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_531870dbdc49002a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_531870dbdc49002a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_531870dbdc49002a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_531870dbdc49002a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_531870dbdc49002a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_531870dbdc49002a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_531870dbdc49002a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_531870dbdc49002a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_531870dbdc49002a)]
    fn rust_531870dbdc49002a(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_531870dbdc49002a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_531870dbdc49002a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_531870DBDC49002A,
        GROUP_NAME,
        "count_rust_invalid_chain_stream_event_531870dbdc49002a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_531870dbdc49002a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_531870dbdc49002a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_531870dbdc49002a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_531870dbdc49002a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_531870dbdc49002a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_531870dbdc49002a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_531870dbdc49002a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_531870dbdc49002a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_531870dbdc49002a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_531870dbdc49002a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_531870dbdc49002a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_531870dbdc49002a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_531870dbdc49002a)]
    fn reference_531870dbdc49002a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_531870dbdc49002a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_00a50d89da03892d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_00A50D89DA03892D,
        GROUP_NAME,
        "count_python_exec_00a50d89da03892d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_00a50d89da03892d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_00a50d89da03892d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_00a50d89da03892d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_00a50d89da03892d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_00a50d89da03892d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_00a50d89da03892d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_00a50d89da03892d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_00a50d89da03892d)]
    #[bench::space_run(args = (8usize), setup = setup_native_00a50d89da03892d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_00a50d89da03892d)]
    #[bench::alternating(args = (10usize), setup = setup_native_00a50d89da03892d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_00a50d89da03892d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_00a50d89da03892d)]
    fn native_00a50d89da03892d(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_00a50d89da03892d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_00a50d89da03892d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_00A50D89DA03892D, GROUP_NAME, "count_rust_exec_00a50d89da03892d")]
    #[bench::empty(args = (0usize), setup = setup_rust_00a50d89da03892d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_00a50d89da03892d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_00a50d89da03892d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_00a50d89da03892d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_00a50d89da03892d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_00a50d89da03892d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_00a50d89da03892d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_00a50d89da03892d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_00a50d89da03892d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_00a50d89da03892d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_00a50d89da03892d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_00a50d89da03892d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_00a50d89da03892d)]
    fn rust_00a50d89da03892d(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_00a50d89da03892d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_00a50d89da03892d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_00A50D89DA03892D,
        GROUP_NAME,
        "count_rust_exec_00a50d89da03892d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_00a50d89da03892d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_00a50d89da03892d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_00a50d89da03892d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_00a50d89da03892d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_00a50d89da03892d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_00a50d89da03892d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_00a50d89da03892d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_00a50d89da03892d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_00a50d89da03892d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_00a50d89da03892d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_00a50d89da03892d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_00a50d89da03892d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_00a50d89da03892d)]
    fn reference_00a50d89da03892d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_00a50d89da03892d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_35e15af913da5ec4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_35E15AF913DA5EC4,
        GROUP_NAME,
        "count_python_sf_src_rust_35e15af913da5ec4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_35e15af913da5ec4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_35e15af913da5ec4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_35e15af913da5ec4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_35e15af913da5ec4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_35e15af913da5ec4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_35e15af913da5ec4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_35e15af913da5ec4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_35e15af913da5ec4)]
    #[bench::space_run(args = (8usize), setup = setup_native_35e15af913da5ec4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_35e15af913da5ec4)]
    #[bench::alternating(args = (10usize), setup = setup_native_35e15af913da5ec4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_35e15af913da5ec4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_35e15af913da5ec4)]
    fn native_35e15af913da5ec4(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_35e15af913da5ec4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_35e15af913da5ec4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_35E15AF913DA5EC4,
        GROUP_NAME,
        "count_rust_sf_src_rust_35e15af913da5ec4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_35e15af913da5ec4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_35e15af913da5ec4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_35e15af913da5ec4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_35e15af913da5ec4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_35e15af913da5ec4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_35e15af913da5ec4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_35e15af913da5ec4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_35e15af913da5ec4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_35e15af913da5ec4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_35e15af913da5ec4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_35e15af913da5ec4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_35e15af913da5ec4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_35e15af913da5ec4)]
    fn rust_35e15af913da5ec4(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_35e15af913da5ec4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_35e15af913da5ec4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_35E15AF913DA5EC4,
        GROUP_NAME,
        "count_rust_sf_src_rust_35e15af913da5ec4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_35e15af913da5ec4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_35e15af913da5ec4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_35e15af913da5ec4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_35e15af913da5ec4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_35e15af913da5ec4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_35e15af913da5ec4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_35e15af913da5ec4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_35e15af913da5ec4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_35e15af913da5ec4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_35e15af913da5ec4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_35e15af913da5ec4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_35e15af913da5ec4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_35e15af913da5ec4)]
    fn reference_35e15af913da5ec4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_35e15af913da5ec4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1fdb71d3ebe6fa04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1FDB71D3EBE6FA04,
        GROUP_NAME,
        "count_python_s_async_def_test_1fdb71d3ebe6fa04"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1fdb71d3ebe6fa04)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1fdb71d3ebe6fa04)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1fdb71d3ebe6fa04)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1fdb71d3ebe6fa04)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1fdb71d3ebe6fa04)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1fdb71d3ebe6fa04)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1fdb71d3ebe6fa04)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1fdb71d3ebe6fa04)]
    #[bench::space_run(args = (8usize), setup = setup_native_1fdb71d3ebe6fa04)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1fdb71d3ebe6fa04)]
    #[bench::alternating(args = (10usize), setup = setup_native_1fdb71d3ebe6fa04)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1fdb71d3ebe6fa04)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1fdb71d3ebe6fa04)]
    fn native_1fdb71d3ebe6fa04(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1fdb71d3ebe6fa04"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1fdb71d3ebe6fa04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1FDB71D3EBE6FA04,
        GROUP_NAME,
        "count_rust_s_async_def_test_1fdb71d3ebe6fa04"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1fdb71d3ebe6fa04)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1fdb71d3ebe6fa04)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1fdb71d3ebe6fa04)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1fdb71d3ebe6fa04)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1fdb71d3ebe6fa04)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1fdb71d3ebe6fa04)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1fdb71d3ebe6fa04)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1fdb71d3ebe6fa04)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1fdb71d3ebe6fa04)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1fdb71d3ebe6fa04)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1fdb71d3ebe6fa04)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1fdb71d3ebe6fa04)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1fdb71d3ebe6fa04)]
    fn rust_1fdb71d3ebe6fa04(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1fdb71d3ebe6fa04"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1fdb71d3ebe6fa04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1FDB71D3EBE6FA04,
        GROUP_NAME,
        "count_rust_s_async_def_test_1fdb71d3ebe6fa04"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1fdb71d3ebe6fa04)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1fdb71d3ebe6fa04)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1fdb71d3ebe6fa04)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1fdb71d3ebe6fa04)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1fdb71d3ebe6fa04)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1fdb71d3ebe6fa04)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1fdb71d3ebe6fa04)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1fdb71d3ebe6fa04)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1fdb71d3ebe6fa04)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1fdb71d3ebe6fa04)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1fdb71d3ebe6fa04)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1fdb71d3ebe6fa04)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1fdb71d3ebe6fa04)]
    fn reference_1fdb71d3ebe6fa04(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1fdb71d3ebe6fa04"
        );
        std::hint::black_box(result)
    }
    fn setup_native_facfef3ab7118aca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FACFEF3AB7118ACA,
        GROUP_NAME,
        "count_python_import_time_s_self_facfef3ab7118aca"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_facfef3ab7118aca)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_facfef3ab7118aca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_facfef3ab7118aca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_facfef3ab7118aca)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_facfef3ab7118aca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_facfef3ab7118aca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_facfef3ab7118aca)]
    #[bench::zero_run(args = (7usize), setup = setup_native_facfef3ab7118aca)]
    #[bench::space_run(args = (8usize), setup = setup_native_facfef3ab7118aca)]
    #[bench::newline_run(args = (9usize), setup = setup_native_facfef3ab7118aca)]
    #[bench::alternating(args = (10usize), setup = setup_native_facfef3ab7118aca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_facfef3ab7118aca)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_facfef3ab7118aca)]
    fn native_facfef3ab7118aca(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_facfef3ab7118aca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_facfef3ab7118aca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FACFEF3AB7118ACA,
        GROUP_NAME,
        "count_rust_import_time_s_self_facfef3ab7118aca"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_facfef3ab7118aca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_facfef3ab7118aca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_facfef3ab7118aca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_facfef3ab7118aca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_facfef3ab7118aca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_facfef3ab7118aca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_facfef3ab7118aca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_facfef3ab7118aca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_facfef3ab7118aca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_facfef3ab7118aca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_facfef3ab7118aca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_facfef3ab7118aca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_facfef3ab7118aca)]
    fn rust_facfef3ab7118aca(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_facfef3ab7118aca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_facfef3ab7118aca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FACFEF3AB7118ACA,
        GROUP_NAME,
        "count_rust_import_time_s_self_facfef3ab7118aca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_facfef3ab7118aca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_facfef3ab7118aca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_facfef3ab7118aca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_facfef3ab7118aca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_facfef3ab7118aca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_facfef3ab7118aca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_facfef3ab7118aca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_facfef3ab7118aca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_facfef3ab7118aca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_facfef3ab7118aca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_facfef3ab7118aca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_facfef3ab7118aca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_facfef3ab7118aca)]
    fn reference_facfef3ab7118aca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_facfef3ab7118aca"
        );
        std::hint::black_box(result)
    }
    fn setup_native_932a4e4212c40ba7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_932A4E4212C40BA7,
        GROUP_NAME,
        "count_python_pattern_932a4e4212c40ba7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_932a4e4212c40ba7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_932a4e4212c40ba7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_932a4e4212c40ba7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_932a4e4212c40ba7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_932a4e4212c40ba7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_932a4e4212c40ba7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_932a4e4212c40ba7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_932a4e4212c40ba7)]
    #[bench::space_run(args = (8usize), setup = setup_native_932a4e4212c40ba7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_932a4e4212c40ba7)]
    #[bench::alternating(args = (10usize), setup = setup_native_932a4e4212c40ba7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_932a4e4212c40ba7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_932a4e4212c40ba7)]
    fn native_932a4e4212c40ba7(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_932a4e4212c40ba7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_932a4e4212c40ba7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_932A4E4212C40BA7,
        GROUP_NAME,
        "count_rust_pattern_932a4e4212c40ba7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_932a4e4212c40ba7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_932a4e4212c40ba7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_932a4e4212c40ba7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_932a4e4212c40ba7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_932a4e4212c40ba7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_932a4e4212c40ba7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_932a4e4212c40ba7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_932a4e4212c40ba7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_932a4e4212c40ba7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_932a4e4212c40ba7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_932a4e4212c40ba7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_932a4e4212c40ba7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_932a4e4212c40ba7)]
    fn rust_932a4e4212c40ba7(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_932a4e4212c40ba7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_932a4e4212c40ba7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_932A4E4212C40BA7,
        GROUP_NAME,
        "count_rust_pattern_932a4e4212c40ba7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_932a4e4212c40ba7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_932a4e4212c40ba7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_932a4e4212c40ba7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_932a4e4212c40ba7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_932a4e4212c40ba7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_932a4e4212c40ba7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_932a4e4212c40ba7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_932a4e4212c40ba7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_932a4e4212c40ba7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_932a4e4212c40ba7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_932a4e4212c40ba7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_932a4e4212c40ba7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_932a4e4212c40ba7)]
    fn reference_932a4e4212c40ba7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_932a4e4212c40ba7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d33196df1a9c57e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D33196DF1A9C57E9,
        GROUP_NAME,
        "count_python_pattern_d33196df1a9c57e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d33196df1a9c57e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d33196df1a9c57e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d33196df1a9c57e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d33196df1a9c57e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d33196df1a9c57e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d33196df1a9c57e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d33196df1a9c57e9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d33196df1a9c57e9)]
    #[bench::space_run(args = (8usize), setup = setup_native_d33196df1a9c57e9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d33196df1a9c57e9)]
    #[bench::alternating(args = (10usize), setup = setup_native_d33196df1a9c57e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d33196df1a9c57e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d33196df1a9c57e9)]
    fn native_d33196df1a9c57e9(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d33196df1a9c57e9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d33196df1a9c57e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D33196DF1A9C57E9,
        GROUP_NAME,
        "count_rust_pattern_d33196df1a9c57e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d33196df1a9c57e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d33196df1a9c57e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d33196df1a9c57e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d33196df1a9c57e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d33196df1a9c57e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d33196df1a9c57e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d33196df1a9c57e9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d33196df1a9c57e9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d33196df1a9c57e9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d33196df1a9c57e9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d33196df1a9c57e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d33196df1a9c57e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d33196df1a9c57e9)]
    fn rust_d33196df1a9c57e9(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d33196df1a9c57e9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d33196df1a9c57e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D33196DF1A9C57E9,
        GROUP_NAME,
        "count_rust_pattern_d33196df1a9c57e9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d33196df1a9c57e9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d33196df1a9c57e9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d33196df1a9c57e9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d33196df1a9c57e9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d33196df1a9c57e9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d33196df1a9c57e9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d33196df1a9c57e9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d33196df1a9c57e9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d33196df1a9c57e9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d33196df1a9c57e9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d33196df1a9c57e9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d33196df1a9c57e9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d33196df1a9c57e9)]
    fn reference_d33196df1a9c57e9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d33196df1a9c57e9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_60de0f19a40820de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_60DE0F19A40820DE,
        GROUP_NAME,
        "count_python_arn_aws_s3_a_60de0f19a40820de"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_60de0f19a40820de)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_60de0f19a40820de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_60de0f19a40820de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_60de0f19a40820de)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_60de0f19a40820de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_60de0f19a40820de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_60de0f19a40820de)]
    #[bench::zero_run(args = (7usize), setup = setup_native_60de0f19a40820de)]
    #[bench::space_run(args = (8usize), setup = setup_native_60de0f19a40820de)]
    #[bench::newline_run(args = (9usize), setup = setup_native_60de0f19a40820de)]
    #[bench::alternating(args = (10usize), setup = setup_native_60de0f19a40820de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_60de0f19a40820de)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_60de0f19a40820de)]
    fn native_60de0f19a40820de(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_60de0f19a40820de"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_60de0f19a40820de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_60DE0F19A40820DE,
        GROUP_NAME,
        "count_rust_arn_aws_s3_a_60de0f19a40820de"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_60de0f19a40820de)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_60de0f19a40820de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_60de0f19a40820de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_60de0f19a40820de)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_60de0f19a40820de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_60de0f19a40820de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_60de0f19a40820de)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_60de0f19a40820de)]
    #[bench::space_run(args = (8usize), setup = setup_rust_60de0f19a40820de)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_60de0f19a40820de)]
    #[bench::alternating(args = (10usize), setup = setup_rust_60de0f19a40820de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_60de0f19a40820de)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_60de0f19a40820de)]
    fn rust_60de0f19a40820de(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_60de0f19a40820de"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_60de0f19a40820de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_60DE0F19A40820DE,
        GROUP_NAME,
        "count_rust_arn_aws_s3_a_60de0f19a40820de"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_60de0f19a40820de)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_60de0f19a40820de)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_60de0f19a40820de)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_60de0f19a40820de)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_60de0f19a40820de)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_60de0f19a40820de)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_60de0f19a40820de)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_60de0f19a40820de)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_60de0f19a40820de)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_60de0f19a40820de)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_60de0f19a40820de)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_60de0f19a40820de)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_60de0f19a40820de)]
    fn reference_60de0f19a40820de(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_60de0f19a40820de"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dd00edab11ab6138(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DD00EDAB11AB6138,
        GROUP_NAME,
        "count_python_arn_aws_s3_outposts_dd00edab11ab6138"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dd00edab11ab6138)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dd00edab11ab6138)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dd00edab11ab6138)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dd00edab11ab6138)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dd00edab11ab6138)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dd00edab11ab6138)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dd00edab11ab6138)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dd00edab11ab6138)]
    #[bench::space_run(args = (8usize), setup = setup_native_dd00edab11ab6138)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dd00edab11ab6138)]
    #[bench::alternating(args = (10usize), setup = setup_native_dd00edab11ab6138)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dd00edab11ab6138)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dd00edab11ab6138)]
    fn native_dd00edab11ab6138(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dd00edab11ab6138"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dd00edab11ab6138(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DD00EDAB11AB6138,
        GROUP_NAME,
        "count_rust_arn_aws_s3_outposts_dd00edab11ab6138"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dd00edab11ab6138)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dd00edab11ab6138)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dd00edab11ab6138)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dd00edab11ab6138)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dd00edab11ab6138)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dd00edab11ab6138)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dd00edab11ab6138)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dd00edab11ab6138)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dd00edab11ab6138)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dd00edab11ab6138)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dd00edab11ab6138)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dd00edab11ab6138)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dd00edab11ab6138)]
    fn rust_dd00edab11ab6138(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dd00edab11ab6138"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dd00edab11ab6138(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DD00EDAB11AB6138,
        GROUP_NAME,
        "count_rust_arn_aws_s3_outposts_dd00edab11ab6138"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dd00edab11ab6138)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dd00edab11ab6138)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dd00edab11ab6138)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dd00edab11ab6138)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dd00edab11ab6138)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dd00edab11ab6138)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dd00edab11ab6138)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dd00edab11ab6138)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dd00edab11ab6138)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dd00edab11ab6138)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dd00edab11ab6138)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dd00edab11ab6138)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dd00edab11ab6138)]
    fn reference_dd00edab11ab6138(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dd00edab11ab6138"
        );
        std::hint::black_box(result)
    }
    fn setup_native_483ef8d638c67154(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_483EF8D638C67154,
        GROUP_NAME,
        "count_python_s_n_n_s_483ef8d638c67154"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_483ef8d638c67154)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_483ef8d638c67154)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_483ef8d638c67154)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_483ef8d638c67154)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_483ef8d638c67154)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_483ef8d638c67154)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_483ef8d638c67154)]
    #[bench::zero_run(args = (7usize), setup = setup_native_483ef8d638c67154)]
    #[bench::space_run(args = (8usize), setup = setup_native_483ef8d638c67154)]
    #[bench::newline_run(args = (9usize), setup = setup_native_483ef8d638c67154)]
    #[bench::alternating(args = (10usize), setup = setup_native_483ef8d638c67154)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_483ef8d638c67154)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_483ef8d638c67154)]
    fn native_483ef8d638c67154(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_483ef8d638c67154"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_483ef8d638c67154(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_483EF8D638C67154,
        GROUP_NAME,
        "count_rust_s_n_n_s_483ef8d638c67154"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_483ef8d638c67154)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_483ef8d638c67154)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_483ef8d638c67154)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_483ef8d638c67154)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_483ef8d638c67154)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_483ef8d638c67154)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_483ef8d638c67154)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_483ef8d638c67154)]
    #[bench::space_run(args = (8usize), setup = setup_rust_483ef8d638c67154)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_483ef8d638c67154)]
    #[bench::alternating(args = (10usize), setup = setup_rust_483ef8d638c67154)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_483ef8d638c67154)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_483ef8d638c67154)]
    fn rust_483ef8d638c67154(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_483ef8d638c67154"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_483ef8d638c67154(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_483EF8D638C67154,
        GROUP_NAME,
        "count_rust_s_n_n_s_483ef8d638c67154"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_483ef8d638c67154)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_483ef8d638c67154)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_483ef8d638c67154)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_483ef8d638c67154)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_483ef8d638c67154)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_483ef8d638c67154)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_483ef8d638c67154)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_483ef8d638c67154)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_483ef8d638c67154)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_483ef8d638c67154)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_483ef8d638c67154)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_483ef8d638c67154)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_483ef8d638c67154)]
    fn reference_483ef8d638c67154(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_483ef8d638c67154"
        );
        std::hint::black_box(result)
    }
    fn setup_native_49de61bc1f2be641(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_49DE61BC1F2BE641,
        GROUP_NAME,
        "count_python_s_async_def_test_49de61bc1f2be641"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_49de61bc1f2be641)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_49de61bc1f2be641)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_49de61bc1f2be641)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_49de61bc1f2be641)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_49de61bc1f2be641)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_49de61bc1f2be641)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_49de61bc1f2be641)]
    #[bench::zero_run(args = (7usize), setup = setup_native_49de61bc1f2be641)]
    #[bench::space_run(args = (8usize), setup = setup_native_49de61bc1f2be641)]
    #[bench::newline_run(args = (9usize), setup = setup_native_49de61bc1f2be641)]
    #[bench::alternating(args = (10usize), setup = setup_native_49de61bc1f2be641)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_49de61bc1f2be641)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_49de61bc1f2be641)]
    fn native_49de61bc1f2be641(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_49de61bc1f2be641"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_49de61bc1f2be641(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_49DE61BC1F2BE641,
        GROUP_NAME,
        "count_rust_s_async_def_test_49de61bc1f2be641"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_49de61bc1f2be641)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_49de61bc1f2be641)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_49de61bc1f2be641)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_49de61bc1f2be641)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_49de61bc1f2be641)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_49de61bc1f2be641)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_49de61bc1f2be641)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_49de61bc1f2be641)]
    #[bench::space_run(args = (8usize), setup = setup_rust_49de61bc1f2be641)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_49de61bc1f2be641)]
    #[bench::alternating(args = (10usize), setup = setup_rust_49de61bc1f2be641)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_49de61bc1f2be641)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_49de61bc1f2be641)]
    fn rust_49de61bc1f2be641(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_49de61bc1f2be641"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_49de61bc1f2be641(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_49DE61BC1F2BE641,
        GROUP_NAME,
        "count_rust_s_async_def_test_49de61bc1f2be641"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_49de61bc1f2be641)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_49de61bc1f2be641)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_49de61bc1f2be641)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_49de61bc1f2be641)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_49de61bc1f2be641)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_49de61bc1f2be641)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_49de61bc1f2be641)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_49de61bc1f2be641)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_49de61bc1f2be641)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_49de61bc1f2be641)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_49de61bc1f2be641)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_49de61bc1f2be641)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_49de61bc1f2be641)]
    fn reference_49de61bc1f2be641(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_49de61bc1f2be641"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f97ee698c97fc57e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F97EE698C97FC57E,
        GROUP_NAME,
        "count_python_class_w_attention_w_f97ee698c97fc57e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f97ee698c97fc57e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f97ee698c97fc57e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f97ee698c97fc57e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f97ee698c97fc57e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f97ee698c97fc57e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f97ee698c97fc57e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f97ee698c97fc57e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f97ee698c97fc57e)]
    #[bench::space_run(args = (8usize), setup = setup_native_f97ee698c97fc57e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f97ee698c97fc57e)]
    #[bench::alternating(args = (10usize), setup = setup_native_f97ee698c97fc57e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f97ee698c97fc57e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f97ee698c97fc57e)]
    fn native_f97ee698c97fc57e(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f97ee698c97fc57e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f97ee698c97fc57e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F97EE698C97FC57E,
        GROUP_NAME,
        "count_rust_class_w_attention_w_f97ee698c97fc57e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f97ee698c97fc57e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f97ee698c97fc57e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f97ee698c97fc57e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f97ee698c97fc57e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f97ee698c97fc57e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f97ee698c97fc57e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f97ee698c97fc57e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f97ee698c97fc57e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f97ee698c97fc57e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f97ee698c97fc57e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f97ee698c97fc57e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f97ee698c97fc57e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f97ee698c97fc57e)]
    fn rust_f97ee698c97fc57e(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f97ee698c97fc57e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f97ee698c97fc57e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F97EE698C97FC57E,
        GROUP_NAME,
        "count_rust_class_w_attention_w_f97ee698c97fc57e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f97ee698c97fc57e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f97ee698c97fc57e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f97ee698c97fc57e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f97ee698c97fc57e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f97ee698c97fc57e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f97ee698c97fc57e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f97ee698c97fc57e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f97ee698c97fc57e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f97ee698c97fc57e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f97ee698c97fc57e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f97ee698c97fc57e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f97ee698c97fc57e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f97ee698c97fc57e)]
    fn reference_f97ee698c97fc57e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f97ee698c97fc57e"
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
                criterion::BenchmarkId::new(NATIVE_A5E8C23EE5F77284.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a5e8c23ee5f77284(regime);
                    bencher.iter(|| native_a5e8c23ee5f77284(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A5E8C23EE5F77284.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a5e8c23ee5f77284(regime);
                    bencher.iter(|| rust_a5e8c23ee5f77284(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A5E8C23EE5F77284.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a5e8c23ee5f77284(regime);
                    bencher.iter(|| reference_a5e8c23ee5f77284(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_227F6A458B22CC58.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_227f6a458b22cc58(regime);
                    bencher.iter(|| native_227f6a458b22cc58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_227F6A458B22CC58.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_227f6a458b22cc58(regime);
                    bencher.iter(|| rust_227f6a458b22cc58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_227F6A458B22CC58.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_227f6a458b22cc58(regime);
                    bencher.iter(|| reference_227f6a458b22cc58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6900B11ECCB1AF2A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6900b11eccb1af2a(regime);
                    bencher.iter(|| native_6900b11eccb1af2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6900B11ECCB1AF2A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6900b11eccb1af2a(regime);
                    bencher.iter(|| rust_6900b11eccb1af2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6900B11ECCB1AF2A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6900b11eccb1af2a(regime);
                    bencher.iter(|| reference_6900b11eccb1af2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D6328117ADEE1AB9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d6328117adee1ab9(regime);
                    bencher.iter(|| native_d6328117adee1ab9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D6328117ADEE1AB9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d6328117adee1ab9(regime);
                    bencher.iter(|| rust_d6328117adee1ab9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D6328117ADEE1AB9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d6328117adee1ab9(regime);
                    bencher.iter(|| reference_d6328117adee1ab9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AC9FF64093DD4CB7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ac9ff64093dd4cb7(regime);
                    bencher.iter(|| native_ac9ff64093dd4cb7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AC9FF64093DD4CB7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ac9ff64093dd4cb7(regime);
                    bencher.iter(|| rust_ac9ff64093dd4cb7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AC9FF64093DD4CB7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ac9ff64093dd4cb7(regime);
                    bencher.iter(|| reference_ac9ff64093dd4cb7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3B9D2755DF2FE719.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3b9d2755df2fe719(regime);
                    bencher.iter(|| native_3b9d2755df2fe719(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3B9D2755DF2FE719.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3b9d2755df2fe719(regime);
                    bencher.iter(|| rust_3b9d2755df2fe719(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3B9D2755DF2FE719.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3b9d2755df2fe719(regime);
                    bencher.iter(|| reference_3b9d2755df2fe719(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2CDB5EE48FA202FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2cdb5ee48fa202fb(regime);
                    bencher.iter(|| native_2cdb5ee48fa202fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2CDB5EE48FA202FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2cdb5ee48fa202fb(regime);
                    bencher.iter(|| rust_2cdb5ee48fa202fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2CDB5EE48FA202FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2cdb5ee48fa202fb(regime);
                    bencher.iter(|| reference_2cdb5ee48fa202fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6905B03BB2F3B2BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6905b03bb2f3b2be(regime);
                    bencher.iter(|| native_6905b03bb2f3b2be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6905B03BB2F3B2BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6905b03bb2f3b2be(regime);
                    bencher.iter(|| rust_6905b03bb2f3b2be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6905B03BB2F3B2BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6905b03bb2f3b2be(regime);
                    bencher.iter(|| reference_6905b03bb2f3b2be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CE3C8009345789C1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ce3c8009345789c1(regime);
                    bencher.iter(|| native_ce3c8009345789c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CE3C8009345789C1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ce3c8009345789c1(regime);
                    bencher.iter(|| rust_ce3c8009345789c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CE3C8009345789C1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ce3c8009345789c1(regime);
                    bencher.iter(|| reference_ce3c8009345789c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5F882CEE990674B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5f882cee990674b7(regime);
                    bencher.iter(|| native_5f882cee990674b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5F882CEE990674B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5f882cee990674b7(regime);
                    bencher.iter(|| rust_5f882cee990674b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5F882CEE990674B7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5f882cee990674b7(regime);
                    bencher.iter(|| reference_5f882cee990674b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EA54CB210EF52E7B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ea54cb210ef52e7b(regime);
                    bencher.iter(|| native_ea54cb210ef52e7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EA54CB210EF52E7B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ea54cb210ef52e7b(regime);
                    bencher.iter(|| rust_ea54cb210ef52e7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EA54CB210EF52E7B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ea54cb210ef52e7b(regime);
                    bencher.iter(|| reference_ea54cb210ef52e7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_029008DFC67EE176.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_029008dfc67ee176(regime);
                    bencher.iter(|| rust_029008dfc67ee176(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_029008DFC67EE176.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_029008dfc67ee176(regime);
                    bencher.iter(|| reference_029008dfc67ee176(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2C2315E0A3BDF03F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2c2315e0a3bdf03f(regime);
                    bencher.iter(|| native_2c2315e0a3bdf03f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2C2315E0A3BDF03F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2c2315e0a3bdf03f(regime);
                    bencher.iter(|| rust_2c2315e0a3bdf03f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2C2315E0A3BDF03F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2c2315e0a3bdf03f(regime);
                    bencher.iter(|| reference_2c2315e0a3bdf03f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FA37D5228D098094.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fa37d5228d098094(regime);
                    bencher.iter(|| native_fa37d5228d098094(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FA37D5228D098094.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fa37d5228d098094(regime);
                    bencher.iter(|| rust_fa37d5228d098094(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FA37D5228D098094.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fa37d5228d098094(regime);
                    bencher.iter(|| reference_fa37d5228d098094(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CF647A63B9E038DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cf647a63b9e038dc(regime);
                    bencher.iter(|| native_cf647a63b9e038dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF647A63B9E038DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf647a63b9e038dc(regime);
                    bencher.iter(|| rust_cf647a63b9e038dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF647A63B9E038DC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf647a63b9e038dc(regime);
                    bencher.iter(|| reference_cf647a63b9e038dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BDFBB8ACA1F69766.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bdfbb8aca1f69766(regime);
                    bencher.iter(|| native_bdfbb8aca1f69766(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BDFBB8ACA1F69766.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bdfbb8aca1f69766(regime);
                    bencher.iter(|| rust_bdfbb8aca1f69766(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BDFBB8ACA1F69766.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bdfbb8aca1f69766(regime);
                    bencher.iter(|| reference_bdfbb8aca1f69766(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E9A77AB52A8E5801.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e9a77ab52a8e5801(regime);
                    bencher.iter(|| native_e9a77ab52a8e5801(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E9A77AB52A8E5801.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e9a77ab52a8e5801(regime);
                    bencher.iter(|| rust_e9a77ab52a8e5801(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E9A77AB52A8E5801.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e9a77ab52a8e5801(regime);
                    bencher.iter(|| reference_e9a77ab52a8e5801(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1818C09B976F8F8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1818c09b976f8f8e(regime);
                    bencher.iter(|| native_1818c09b976f8f8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1818C09B976F8F8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1818c09b976f8f8e(regime);
                    bencher.iter(|| rust_1818c09b976f8f8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1818C09B976F8F8E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1818c09b976f8f8e(regime);
                    bencher.iter(|| reference_1818c09b976f8f8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DD9EBD749D1986BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dd9ebd749d1986be(regime);
                    bencher.iter(|| native_dd9ebd749d1986be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DD9EBD749D1986BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dd9ebd749d1986be(regime);
                    bencher.iter(|| rust_dd9ebd749d1986be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DD9EBD749D1986BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dd9ebd749d1986be(regime);
                    bencher.iter(|| reference_dd9ebd749d1986be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_666BFB285B684795.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_666bfb285b684795(regime);
                    bencher.iter(|| native_666bfb285b684795(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_666BFB285B684795.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_666bfb285b684795(regime);
                    bencher.iter(|| rust_666bfb285b684795(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_666BFB285B684795.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_666bfb285b684795(regime);
                    bencher.iter(|| reference_666bfb285b684795(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_531870DBDC49002A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_531870dbdc49002a(regime);
                    bencher.iter(|| rust_531870dbdc49002a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_531870DBDC49002A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_531870dbdc49002a(regime);
                    bencher.iter(|| reference_531870dbdc49002a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_00A50D89DA03892D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_00a50d89da03892d(regime);
                    bencher.iter(|| native_00a50d89da03892d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_00A50D89DA03892D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_00a50d89da03892d(regime);
                    bencher.iter(|| rust_00a50d89da03892d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_00A50D89DA03892D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_00a50d89da03892d(regime);
                    bencher.iter(|| reference_00a50d89da03892d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_35E15AF913DA5EC4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_35e15af913da5ec4(regime);
                    bencher.iter(|| native_35e15af913da5ec4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_35E15AF913DA5EC4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_35e15af913da5ec4(regime);
                    bencher.iter(|| rust_35e15af913da5ec4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_35E15AF913DA5EC4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_35e15af913da5ec4(regime);
                    bencher.iter(|| reference_35e15af913da5ec4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1FDB71D3EBE6FA04.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1fdb71d3ebe6fa04(regime);
                    bencher.iter(|| native_1fdb71d3ebe6fa04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1FDB71D3EBE6FA04.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1fdb71d3ebe6fa04(regime);
                    bencher.iter(|| rust_1fdb71d3ebe6fa04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1FDB71D3EBE6FA04.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1fdb71d3ebe6fa04(regime);
                    bencher.iter(|| reference_1fdb71d3ebe6fa04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FACFEF3AB7118ACA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_facfef3ab7118aca(regime);
                    bencher.iter(|| native_facfef3ab7118aca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FACFEF3AB7118ACA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_facfef3ab7118aca(regime);
                    bencher.iter(|| rust_facfef3ab7118aca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FACFEF3AB7118ACA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_facfef3ab7118aca(regime);
                    bencher.iter(|| reference_facfef3ab7118aca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_932A4E4212C40BA7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_932a4e4212c40ba7(regime);
                    bencher.iter(|| native_932a4e4212c40ba7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_932A4E4212C40BA7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_932a4e4212c40ba7(regime);
                    bencher.iter(|| rust_932a4e4212c40ba7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_932A4E4212C40BA7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_932a4e4212c40ba7(regime);
                    bencher.iter(|| reference_932a4e4212c40ba7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D33196DF1A9C57E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d33196df1a9c57e9(regime);
                    bencher.iter(|| native_d33196df1a9c57e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D33196DF1A9C57E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d33196df1a9c57e9(regime);
                    bencher.iter(|| rust_d33196df1a9c57e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D33196DF1A9C57E9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d33196df1a9c57e9(regime);
                    bencher.iter(|| reference_d33196df1a9c57e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_60DE0F19A40820DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_60de0f19a40820de(regime);
                    bencher.iter(|| native_60de0f19a40820de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_60DE0F19A40820DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_60de0f19a40820de(regime);
                    bencher.iter(|| rust_60de0f19a40820de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_60DE0F19A40820DE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_60de0f19a40820de(regime);
                    bencher.iter(|| reference_60de0f19a40820de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DD00EDAB11AB6138.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dd00edab11ab6138(regime);
                    bencher.iter(|| native_dd00edab11ab6138(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DD00EDAB11AB6138.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dd00edab11ab6138(regime);
                    bencher.iter(|| rust_dd00edab11ab6138(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DD00EDAB11AB6138.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dd00edab11ab6138(regime);
                    bencher.iter(|| reference_dd00edab11ab6138(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_483EF8D638C67154.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_483ef8d638c67154(regime);
                    bencher.iter(|| native_483ef8d638c67154(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_483EF8D638C67154.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_483ef8d638c67154(regime);
                    bencher.iter(|| rust_483ef8d638c67154(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_483EF8D638C67154.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_483ef8d638c67154(regime);
                    bencher.iter(|| reference_483ef8d638c67154(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_49DE61BC1F2BE641.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_49de61bc1f2be641(regime);
                    bencher.iter(|| native_49de61bc1f2be641(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_49DE61BC1F2BE641.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_49de61bc1f2be641(regime);
                    bencher.iter(|| rust_49de61bc1f2be641(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_49DE61BC1F2BE641.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_49de61bc1f2be641(regime);
                    bencher.iter(|| reference_49de61bc1f2be641(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F97EE698C97FC57E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f97ee698c97fc57e(regime);
                    bencher.iter(|| native_f97ee698c97fc57e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F97EE698C97FC57E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f97ee698c97fc57e(regime);
                    bencher.iter(|| rust_f97ee698c97fc57e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F97EE698C97FC57E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f97ee698c97fc57e(regime);
                    bencher.iter(|| reference_f97ee698c97fc57e(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_A5E8C23EE5F77284 , RUST_A5E8C23EE5F77284 , REFERENCE_A5E8C23EE5F77284 , NATIVE_227F6A458B22CC58 , RUST_227F6A458B22CC58 , REFERENCE_227F6A458B22CC58 , NATIVE_6900B11ECCB1AF2A , RUST_6900B11ECCB1AF2A , REFERENCE_6900B11ECCB1AF2A , NATIVE_D6328117ADEE1AB9 , RUST_D6328117ADEE1AB9 , REFERENCE_D6328117ADEE1AB9 , NATIVE_AC9FF64093DD4CB7 , RUST_AC9FF64093DD4CB7 , REFERENCE_AC9FF64093DD4CB7 , NATIVE_3B9D2755DF2FE719 , RUST_3B9D2755DF2FE719 , REFERENCE_3B9D2755DF2FE719 , NATIVE_2CDB5EE48FA202FB , RUST_2CDB5EE48FA202FB , REFERENCE_2CDB5EE48FA202FB , NATIVE_6905B03BB2F3B2BE , RUST_6905B03BB2F3B2BE , REFERENCE_6905B03BB2F3B2BE , NATIVE_CE3C8009345789C1 , RUST_CE3C8009345789C1 , REFERENCE_CE3C8009345789C1 , NATIVE_5F882CEE990674B7 , RUST_5F882CEE990674B7 , REFERENCE_5F882CEE990674B7 , NATIVE_EA54CB210EF52E7B , RUST_EA54CB210EF52E7B , REFERENCE_EA54CB210EF52E7B , RUST_029008DFC67EE176 , REFERENCE_029008DFC67EE176 , NATIVE_2C2315E0A3BDF03F , RUST_2C2315E0A3BDF03F , REFERENCE_2C2315E0A3BDF03F , NATIVE_FA37D5228D098094 , RUST_FA37D5228D098094 , REFERENCE_FA37D5228D098094 , NATIVE_CF647A63B9E038DC , RUST_CF647A63B9E038DC , REFERENCE_CF647A63B9E038DC , NATIVE_BDFBB8ACA1F69766 , RUST_BDFBB8ACA1F69766 , REFERENCE_BDFBB8ACA1F69766 , NATIVE_E9A77AB52A8E5801 , RUST_E9A77AB52A8E5801 , REFERENCE_E9A77AB52A8E5801 , NATIVE_1818C09B976F8F8E , RUST_1818C09B976F8F8E , REFERENCE_1818C09B976F8F8E , NATIVE_DD9EBD749D1986BE , RUST_DD9EBD749D1986BE , REFERENCE_DD9EBD749D1986BE , NATIVE_666BFB285B684795 , RUST_666BFB285B684795 , REFERENCE_666BFB285B684795 , RUST_531870DBDC49002A , REFERENCE_531870DBDC49002A , NATIVE_00A50D89DA03892D , RUST_00A50D89DA03892D , REFERENCE_00A50D89DA03892D , NATIVE_35E15AF913DA5EC4 , RUST_35E15AF913DA5EC4 , REFERENCE_35E15AF913DA5EC4 , NATIVE_1FDB71D3EBE6FA04 , RUST_1FDB71D3EBE6FA04 , REFERENCE_1FDB71D3EBE6FA04 , NATIVE_FACFEF3AB7118ACA , RUST_FACFEF3AB7118ACA , REFERENCE_FACFEF3AB7118ACA , NATIVE_932A4E4212C40BA7 , RUST_932A4E4212C40BA7 , REFERENCE_932A4E4212C40BA7 , NATIVE_D33196DF1A9C57E9 , RUST_D33196DF1A9C57E9 , REFERENCE_D33196DF1A9C57E9 , NATIVE_60DE0F19A40820DE , RUST_60DE0F19A40820DE , REFERENCE_60DE0F19A40820DE , NATIVE_DD00EDAB11AB6138 , RUST_DD00EDAB11AB6138 , REFERENCE_DD00EDAB11AB6138 , NATIVE_483EF8D638C67154 , RUST_483EF8D638C67154 , REFERENCE_483EF8D638C67154 , NATIVE_49DE61BC1F2BE641 , RUST_49DE61BC1F2BE641 , REFERENCE_49DE61BC1F2BE641 , NATIVE_F97EE698C97FC57E , RUST_F97EE698C97FC57E , REFERENCE_F97EE698C97FC57E] , } , } ,);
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
