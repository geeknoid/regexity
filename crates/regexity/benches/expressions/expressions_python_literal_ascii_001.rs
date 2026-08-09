//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_literal_ascii_001";
regexity::regex!(
    Native0,
    "getPlayers\\(\\)\\.getLocal\\(\\)",
    dialect = Python
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "getPlayers\\(\\)\\.getLocal\\(\\)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "/system/bin", dialect = Python);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "/system/bin", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, ",", dialect = Python);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, ",", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, ":", dialect = Python);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, ":", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "b", dialect = Python);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "b", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "Tool `google_calendar` returned:",
    dialect = Python
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "Tool `google_calendar` returned:", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "multi step echo then time", dialect = Python);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "multi step echo then time", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "getNpcs\\(\\)", dialect = Python);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "getNpcs\\(\\)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "reborn builtin time", dialect = Python);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "reborn builtin time", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "issue 1780 empty reply", dialect = Python);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "issue 1780 empty reply", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "\\[CANARY-WORKFLOW-CRM-CLASSIFY\\]",
    dialect = Python
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\[CANARY-WORKFLOW-CRM-CLASSIFY\\]", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "parallel echo and time", dialect = Python);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "parallel echo and time", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "produce a downloadable csv and pdf",
    dialect = Python
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "produce a downloadable csv and pdf", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "ihelp", dialect = Python);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "ihelp", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "digest ", dialect = Python);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "digest ", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "Players\\.getLocal\\(\\)", dialect = Python);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "Players\\.getLocal\\(\\)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "editable composer slow response",
    dialect = Python
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "editable composer slow response", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "long response", dialect = Python);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "long response", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "issue 1780 truncated tool call", dialect = Python);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "issue 1780 truncated tool call", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, ":exclude:", dialect = Python);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, ":exclude:", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "create a google calendar event titled",
    dialect = Python
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "create a google calendar event titled",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
static ENTRIES: [support::Entry; 21usize] = [
    support::Entry {
        local: 0usize,
        index: 15395usize,
        id: "a0b26ef7c6b395aa",
        pattern: "getPlayers\\(\\)\\.getLocal\\(\\)",
        engine: "Python re",
        url: "https://github.com/ProxyLandLLC/Dreambot-MCP-w-Best-Practices-4.0-API/blob/85b11808fc925f47958a31f503147c591ccb3538/tests/validation/test_java_syntax.py#L31",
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
        index: 15365usize,
        id: "a875a76036830ad9",
        pattern: "/system/bin",
        engine: "Python re",
        url: "https://github.com/gomesrocha/MobiSec/blob/b133221b6450ecd421f1d65588a07441278a0cda/androbugs/androbugs.py#L1146",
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
        index: 14914usize,
        id: "af63a14c8601884b",
        pattern: ",",
        engine: "Python re",
        url: "https://github.com/JuanBindez/pytubefix/blob/eeae13f5ee6dfb0e43124b654023ce93a3ac3bb5/pytubefix/parser.py#L159",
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
        index: 15177usize,
        id: "af63b74c8601adad",
        pattern: ":",
        engine: "Python re",
        url: "https://github.com/apache/airflow/blob/39b5871e16f8b89e6c1a4b7fdabd39220bef22bf/airflow-core/tests/unit/core/test_configuration.py#L1257",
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
        index: 15556usize,
        id: "af63df4c8601f1a5",
        pattern: "b",
        engine: "Python re",
        url: "https://github.com/pathakpk7/Social_Media_Post_and_Caption_Generator/blob/33c75b4df8e2a11af1ea91d6a59dd7ea1d3629e2/.venv/Lib/site-packages/pandas/tests/extension/test_arrow.py#L1859",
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
        index: 15211usize,
        id: "b047050adaec12ea",
        pattern: "Tool `google_calendar` returned:",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L85",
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
        index: 15183usize,
        id: "b44a05fd670f6cdd",
        pattern: "multi step echo then time",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L133",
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
        index: 15394usize,
        id: "b946981cf852e82c",
        pattern: "getNpcs\\(\\)",
        engine: "Python re",
        url: "https://github.com/ProxyLandLLC/Dreambot-MCP-w-Best-Practices-4.0-API/blob/85b11808fc925f47958a31f503147c591ccb3538/tests/validation/test_java_syntax.py#L30",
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
        index: 15223usize,
        id: "ba5ba3dc8a36d4c1",
        pattern: "reborn builtin time",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L230",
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
        index: 15181usize,
        id: "c1b5bf74baadd2c1",
        pattern: "issue 1780 empty reply",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L131",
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
        index: 15239usize,
        id: "c59f435c288bb5a7",
        pattern: "\\[CANARY-WORKFLOW-CRM-CLASSIFY\\]",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L550",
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
        index: 15221usize,
        id: "c69e1ea4f0632b23",
        pattern: "parallel echo and time",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L217",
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
        index: 15202usize,
        id: "c79af39b4dd836c7",
        pattern: "produce a downloadable csv and pdf",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L48",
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
        index: 14955usize,
        id: "cca173a042003687",
        pattern: "ihelp",
        engine: "Python re",
        url: "https://github.com/1Danish-00/CompressorBot/blob/736029df9f2862d84fdc67bff78881a44a678d06/start.py#L94",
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
        index: 15367usize,
        id: "d19b3133f02d1587",
        pattern: "digest ",
        engine: "Python re",
        url: "https://github.com/Anonymous-0P/RotraProd/blob/eca20ef15177c061a69067b2ebd2791d6112eb71/.venv312/Lib/site-packages/requests/auth.py#L262",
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
        index: 15396usize,
        id: "dbc0f47fc7e1c423",
        pattern: "Players\\.getLocal\\(\\)",
        engine: "Python re",
        url: "https://github.com/ProxyLandLLC/Dreambot-MCP-w-Best-Practices-4.0-API/blob/85b11808fc925f47958a31f503147c591ccb3538/tests/validation/test_java_syntax.py#L32",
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
        index: 15264usize,
        id: "e2f0705b66135cdd",
        pattern: "editable composer slow response",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L1409",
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
        index: 15218usize,
        id: "e9bcda6ea40d6532",
        pattern: "long response",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L107",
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
        index: 15180usize,
        id: "ed67639c1ec67dfc",
        pattern: "issue 1780 truncated tool call",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L127",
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
        index: 15145usize,
        id: "f6ba15d2338e45c1",
        pattern: ":exclude:",
        engine: "Python re",
        url: "https://github.com/SAQ-047/Data-Analysis/blob/50f156f0784962e525658b8cf4adb7d54387629a/newvenv/Lib/site-packages/numpy/distutils/conv_template.py#L157",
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
        index: 15190usize,
        id: "fa2874029f053841",
        pattern: "create a google calendar event titled",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L160",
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
];
mod measurements {
    use super::*;
    fn setup_rust_a0b26ef7c6b395aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A0B26EF7C6B395AA,
        GROUP_NAME,
        "count_rust_getplayers_getlocal_a0b26ef7c6b395aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a0b26ef7c6b395aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a0b26ef7c6b395aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a0b26ef7c6b395aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a0b26ef7c6b395aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a0b26ef7c6b395aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a0b26ef7c6b395aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a0b26ef7c6b395aa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a0b26ef7c6b395aa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a0b26ef7c6b395aa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a0b26ef7c6b395aa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a0b26ef7c6b395aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a0b26ef7c6b395aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a0b26ef7c6b395aa)]
    fn rust_a0b26ef7c6b395aa(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a0b26ef7c6b395aa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a0b26ef7c6b395aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A0B26EF7C6B395AA,
        GROUP_NAME,
        "count_rust_getplayers_getlocal_a0b26ef7c6b395aa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a0b26ef7c6b395aa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a0b26ef7c6b395aa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a0b26ef7c6b395aa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a0b26ef7c6b395aa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a0b26ef7c6b395aa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a0b26ef7c6b395aa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a0b26ef7c6b395aa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a0b26ef7c6b395aa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a0b26ef7c6b395aa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a0b26ef7c6b395aa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a0b26ef7c6b395aa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a0b26ef7c6b395aa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a0b26ef7c6b395aa)]
    fn reference_a0b26ef7c6b395aa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a0b26ef7c6b395aa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a875a76036830ad9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A875A76036830AD9,
        GROUP_NAME,
        "count_rust_system_bin_a875a76036830ad9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a875a76036830ad9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a875a76036830ad9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a875a76036830ad9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a875a76036830ad9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a875a76036830ad9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a875a76036830ad9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a875a76036830ad9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a875a76036830ad9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a875a76036830ad9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a875a76036830ad9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a875a76036830ad9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a875a76036830ad9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a875a76036830ad9)]
    fn rust_a875a76036830ad9(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a875a76036830ad9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a875a76036830ad9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A875A76036830AD9,
        GROUP_NAME,
        "count_rust_system_bin_a875a76036830ad9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a875a76036830ad9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a875a76036830ad9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a875a76036830ad9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a875a76036830ad9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a875a76036830ad9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a875a76036830ad9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a875a76036830ad9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a875a76036830ad9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a875a76036830ad9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a875a76036830ad9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a875a76036830ad9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a875a76036830ad9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a875a76036830ad9)]
    fn reference_a875a76036830ad9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a875a76036830ad9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_af63a14c8601884b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AF63A14C8601884B,
        GROUP_NAME,
        "count_rust_pattern_af63a14c8601884b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_af63a14c8601884b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_af63a14c8601884b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_af63a14c8601884b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_af63a14c8601884b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_af63a14c8601884b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_af63a14c8601884b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_af63a14c8601884b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_af63a14c8601884b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_af63a14c8601884b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_af63a14c8601884b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_af63a14c8601884b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_af63a14c8601884b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_af63a14c8601884b)]
    fn rust_af63a14c8601884b(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_af63a14c8601884b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af63a14c8601884b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF63A14C8601884B,
        GROUP_NAME,
        "count_rust_pattern_af63a14c8601884b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af63a14c8601884b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af63a14c8601884b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af63a14c8601884b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af63a14c8601884b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af63a14c8601884b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af63a14c8601884b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af63a14c8601884b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af63a14c8601884b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af63a14c8601884b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af63a14c8601884b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af63a14c8601884b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af63a14c8601884b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af63a14c8601884b)]
    fn reference_af63a14c8601884b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af63a14c8601884b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_af63b74c8601adad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AF63B74C8601ADAD,
        GROUP_NAME,
        "count_rust_pattern_af63b74c8601adad"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_af63b74c8601adad)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_af63b74c8601adad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_af63b74c8601adad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_af63b74c8601adad)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_af63b74c8601adad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_af63b74c8601adad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_af63b74c8601adad)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_af63b74c8601adad)]
    #[bench::space_run(args = (8usize), setup = setup_rust_af63b74c8601adad)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_af63b74c8601adad)]
    #[bench::alternating(args = (10usize), setup = setup_rust_af63b74c8601adad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_af63b74c8601adad)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_af63b74c8601adad)]
    fn rust_af63b74c8601adad(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_af63b74c8601adad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af63b74c8601adad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF63B74C8601ADAD,
        GROUP_NAME,
        "count_rust_pattern_af63b74c8601adad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af63b74c8601adad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af63b74c8601adad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af63b74c8601adad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af63b74c8601adad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af63b74c8601adad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af63b74c8601adad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af63b74c8601adad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af63b74c8601adad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af63b74c8601adad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af63b74c8601adad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af63b74c8601adad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af63b74c8601adad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af63b74c8601adad)]
    fn reference_af63b74c8601adad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af63b74c8601adad"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_af63df4c8601f1a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AF63DF4C8601F1A5, GROUP_NAME, "count_rust_b_af63df4c8601f1a5")]
    #[bench::empty(args = (0usize), setup = setup_rust_af63df4c8601f1a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_af63df4c8601f1a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_af63df4c8601f1a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_af63df4c8601f1a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_af63df4c8601f1a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_af63df4c8601f1a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_af63df4c8601f1a5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_af63df4c8601f1a5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_af63df4c8601f1a5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_af63df4c8601f1a5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_af63df4c8601f1a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_af63df4c8601f1a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_af63df4c8601f1a5)]
    fn rust_af63df4c8601f1a5(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_af63df4c8601f1a5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af63df4c8601f1a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF63DF4C8601F1A5,
        GROUP_NAME,
        "count_rust_b_af63df4c8601f1a5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af63df4c8601f1a5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af63df4c8601f1a5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af63df4c8601f1a5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af63df4c8601f1a5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af63df4c8601f1a5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af63df4c8601f1a5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af63df4c8601f1a5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af63df4c8601f1a5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af63df4c8601f1a5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af63df4c8601f1a5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af63df4c8601f1a5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af63df4c8601f1a5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af63df4c8601f1a5)]
    fn reference_af63df4c8601f1a5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af63df4c8601f1a5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b047050adaec12ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B047050ADAEC12EA,
        GROUP_NAME,
        "count_rust_tool_google_calendar_returne_b047050adaec12ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b047050adaec12ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b047050adaec12ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b047050adaec12ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b047050adaec12ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b047050adaec12ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b047050adaec12ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b047050adaec12ea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b047050adaec12ea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b047050adaec12ea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b047050adaec12ea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b047050adaec12ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b047050adaec12ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b047050adaec12ea)]
    fn rust_b047050adaec12ea(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b047050adaec12ea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b047050adaec12ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B047050ADAEC12EA,
        GROUP_NAME,
        "count_rust_tool_google_calendar_returne_b047050adaec12ea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b047050adaec12ea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b047050adaec12ea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b047050adaec12ea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b047050adaec12ea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b047050adaec12ea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b047050adaec12ea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b047050adaec12ea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b047050adaec12ea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b047050adaec12ea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b047050adaec12ea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b047050adaec12ea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b047050adaec12ea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b047050adaec12ea)]
    fn reference_b047050adaec12ea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b047050adaec12ea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b44a05fd670f6cdd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B44A05FD670F6CDD,
        GROUP_NAME,
        "count_rust_multi_step_echo_then_b44a05fd670f6cdd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b44a05fd670f6cdd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b44a05fd670f6cdd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b44a05fd670f6cdd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b44a05fd670f6cdd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b44a05fd670f6cdd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b44a05fd670f6cdd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b44a05fd670f6cdd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b44a05fd670f6cdd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b44a05fd670f6cdd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b44a05fd670f6cdd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b44a05fd670f6cdd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b44a05fd670f6cdd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b44a05fd670f6cdd)]
    fn rust_b44a05fd670f6cdd(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b44a05fd670f6cdd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b44a05fd670f6cdd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B44A05FD670F6CDD,
        GROUP_NAME,
        "count_rust_multi_step_echo_then_b44a05fd670f6cdd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b44a05fd670f6cdd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b44a05fd670f6cdd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b44a05fd670f6cdd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b44a05fd670f6cdd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b44a05fd670f6cdd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b44a05fd670f6cdd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b44a05fd670f6cdd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b44a05fd670f6cdd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b44a05fd670f6cdd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b44a05fd670f6cdd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b44a05fd670f6cdd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b44a05fd670f6cdd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b44a05fd670f6cdd)]
    fn reference_b44a05fd670f6cdd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b44a05fd670f6cdd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b946981cf852e82c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B946981CF852E82C,
        GROUP_NAME,
        "count_rust_getnpcs_b946981cf852e82c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b946981cf852e82c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b946981cf852e82c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b946981cf852e82c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b946981cf852e82c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b946981cf852e82c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b946981cf852e82c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b946981cf852e82c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b946981cf852e82c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b946981cf852e82c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b946981cf852e82c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b946981cf852e82c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b946981cf852e82c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b946981cf852e82c)]
    fn rust_b946981cf852e82c(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b946981cf852e82c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b946981cf852e82c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B946981CF852E82C,
        GROUP_NAME,
        "count_rust_getnpcs_b946981cf852e82c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b946981cf852e82c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b946981cf852e82c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b946981cf852e82c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b946981cf852e82c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b946981cf852e82c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b946981cf852e82c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b946981cf852e82c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b946981cf852e82c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b946981cf852e82c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b946981cf852e82c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b946981cf852e82c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b946981cf852e82c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b946981cf852e82c)]
    fn reference_b946981cf852e82c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b946981cf852e82c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ba5ba3dc8a36d4c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BA5BA3DC8A36D4C1,
        GROUP_NAME,
        "count_rust_reborn_builtin_time_ba5ba3dc8a36d4c1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ba5ba3dc8a36d4c1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ba5ba3dc8a36d4c1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ba5ba3dc8a36d4c1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ba5ba3dc8a36d4c1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ba5ba3dc8a36d4c1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ba5ba3dc8a36d4c1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ba5ba3dc8a36d4c1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ba5ba3dc8a36d4c1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ba5ba3dc8a36d4c1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ba5ba3dc8a36d4c1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ba5ba3dc8a36d4c1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ba5ba3dc8a36d4c1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ba5ba3dc8a36d4c1)]
    fn rust_ba5ba3dc8a36d4c1(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ba5ba3dc8a36d4c1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ba5ba3dc8a36d4c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BA5BA3DC8A36D4C1,
        GROUP_NAME,
        "count_rust_reborn_builtin_time_ba5ba3dc8a36d4c1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ba5ba3dc8a36d4c1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ba5ba3dc8a36d4c1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ba5ba3dc8a36d4c1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ba5ba3dc8a36d4c1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ba5ba3dc8a36d4c1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ba5ba3dc8a36d4c1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ba5ba3dc8a36d4c1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ba5ba3dc8a36d4c1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ba5ba3dc8a36d4c1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ba5ba3dc8a36d4c1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ba5ba3dc8a36d4c1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ba5ba3dc8a36d4c1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ba5ba3dc8a36d4c1)]
    fn reference_ba5ba3dc8a36d4c1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ba5ba3dc8a36d4c1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c1b5bf74baadd2c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C1B5BF74BAADD2C1,
        GROUP_NAME,
        "count_rust_issue_1780_empty_reply_c1b5bf74baadd2c1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c1b5bf74baadd2c1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c1b5bf74baadd2c1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c1b5bf74baadd2c1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c1b5bf74baadd2c1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c1b5bf74baadd2c1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c1b5bf74baadd2c1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c1b5bf74baadd2c1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c1b5bf74baadd2c1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c1b5bf74baadd2c1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c1b5bf74baadd2c1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c1b5bf74baadd2c1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c1b5bf74baadd2c1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c1b5bf74baadd2c1)]
    fn rust_c1b5bf74baadd2c1(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c1b5bf74baadd2c1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c1b5bf74baadd2c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C1B5BF74BAADD2C1,
        GROUP_NAME,
        "count_rust_issue_1780_empty_reply_c1b5bf74baadd2c1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c1b5bf74baadd2c1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c1b5bf74baadd2c1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c1b5bf74baadd2c1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c1b5bf74baadd2c1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c1b5bf74baadd2c1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c1b5bf74baadd2c1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c1b5bf74baadd2c1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c1b5bf74baadd2c1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c1b5bf74baadd2c1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c1b5bf74baadd2c1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c1b5bf74baadd2c1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c1b5bf74baadd2c1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c1b5bf74baadd2c1)]
    fn reference_c1b5bf74baadd2c1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c1b5bf74baadd2c1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c59f435c288bb5a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C59F435C288BB5A7,
        GROUP_NAME,
        "count_rust_canary_workflow_crm_classify_c59f435c288bb5a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c59f435c288bb5a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c59f435c288bb5a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c59f435c288bb5a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c59f435c288bb5a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c59f435c288bb5a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c59f435c288bb5a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c59f435c288bb5a7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c59f435c288bb5a7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c59f435c288bb5a7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c59f435c288bb5a7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c59f435c288bb5a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c59f435c288bb5a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c59f435c288bb5a7)]
    fn rust_c59f435c288bb5a7(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c59f435c288bb5a7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c59f435c288bb5a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C59F435C288BB5A7,
        GROUP_NAME,
        "count_rust_canary_workflow_crm_classify_c59f435c288bb5a7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c59f435c288bb5a7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c59f435c288bb5a7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c59f435c288bb5a7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c59f435c288bb5a7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c59f435c288bb5a7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c59f435c288bb5a7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c59f435c288bb5a7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c59f435c288bb5a7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c59f435c288bb5a7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c59f435c288bb5a7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c59f435c288bb5a7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c59f435c288bb5a7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c59f435c288bb5a7)]
    fn reference_c59f435c288bb5a7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c59f435c288bb5a7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c69e1ea4f0632b23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C69E1EA4F0632B23,
        GROUP_NAME,
        "count_rust_parallel_echo_and_time_c69e1ea4f0632b23"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c69e1ea4f0632b23)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c69e1ea4f0632b23)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c69e1ea4f0632b23)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c69e1ea4f0632b23)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c69e1ea4f0632b23)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c69e1ea4f0632b23)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c69e1ea4f0632b23)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c69e1ea4f0632b23)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c69e1ea4f0632b23)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c69e1ea4f0632b23)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c69e1ea4f0632b23)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c69e1ea4f0632b23)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c69e1ea4f0632b23)]
    fn rust_c69e1ea4f0632b23(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c69e1ea4f0632b23"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c69e1ea4f0632b23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C69E1EA4F0632B23,
        GROUP_NAME,
        "count_rust_parallel_echo_and_time_c69e1ea4f0632b23"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c69e1ea4f0632b23)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c69e1ea4f0632b23)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c69e1ea4f0632b23)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c69e1ea4f0632b23)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c69e1ea4f0632b23)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c69e1ea4f0632b23)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c69e1ea4f0632b23)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c69e1ea4f0632b23)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c69e1ea4f0632b23)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c69e1ea4f0632b23)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c69e1ea4f0632b23)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c69e1ea4f0632b23)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c69e1ea4f0632b23)]
    fn reference_c69e1ea4f0632b23(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c69e1ea4f0632b23"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c79af39b4dd836c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C79AF39B4DD836C7,
        GROUP_NAME,
        "count_rust_produce_a_downloadable_csv_c79af39b4dd836c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c79af39b4dd836c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c79af39b4dd836c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c79af39b4dd836c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c79af39b4dd836c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c79af39b4dd836c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c79af39b4dd836c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c79af39b4dd836c7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c79af39b4dd836c7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c79af39b4dd836c7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c79af39b4dd836c7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c79af39b4dd836c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c79af39b4dd836c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c79af39b4dd836c7)]
    fn rust_c79af39b4dd836c7(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c79af39b4dd836c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c79af39b4dd836c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C79AF39B4DD836C7,
        GROUP_NAME,
        "count_rust_produce_a_downloadable_csv_c79af39b4dd836c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c79af39b4dd836c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c79af39b4dd836c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c79af39b4dd836c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c79af39b4dd836c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c79af39b4dd836c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c79af39b4dd836c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c79af39b4dd836c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c79af39b4dd836c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c79af39b4dd836c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c79af39b4dd836c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c79af39b4dd836c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c79af39b4dd836c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c79af39b4dd836c7)]
    fn reference_c79af39b4dd836c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c79af39b4dd836c7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cca173a042003687(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CCA173A042003687, GROUP_NAME, "count_rust_ihelp_cca173a042003687")]
    #[bench::empty(args = (0usize), setup = setup_rust_cca173a042003687)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cca173a042003687)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cca173a042003687)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cca173a042003687)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cca173a042003687)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cca173a042003687)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cca173a042003687)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cca173a042003687)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cca173a042003687)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cca173a042003687)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cca173a042003687)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cca173a042003687)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cca173a042003687)]
    fn rust_cca173a042003687(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cca173a042003687"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cca173a042003687(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CCA173A042003687,
        GROUP_NAME,
        "count_rust_ihelp_cca173a042003687"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cca173a042003687)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cca173a042003687)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cca173a042003687)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cca173a042003687)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cca173a042003687)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cca173a042003687)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cca173a042003687)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cca173a042003687)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cca173a042003687)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cca173a042003687)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cca173a042003687)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cca173a042003687)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cca173a042003687)]
    fn reference_cca173a042003687(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cca173a042003687"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d19b3133f02d1587(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D19B3133F02D1587,
        GROUP_NAME,
        "count_rust_digest_d19b3133f02d1587"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d19b3133f02d1587)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d19b3133f02d1587)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d19b3133f02d1587)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d19b3133f02d1587)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d19b3133f02d1587)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d19b3133f02d1587)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d19b3133f02d1587)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d19b3133f02d1587)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d19b3133f02d1587)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d19b3133f02d1587)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d19b3133f02d1587)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d19b3133f02d1587)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d19b3133f02d1587)]
    fn rust_d19b3133f02d1587(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d19b3133f02d1587"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d19b3133f02d1587(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D19B3133F02D1587,
        GROUP_NAME,
        "count_rust_digest_d19b3133f02d1587"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d19b3133f02d1587)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d19b3133f02d1587)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d19b3133f02d1587)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d19b3133f02d1587)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d19b3133f02d1587)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d19b3133f02d1587)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d19b3133f02d1587)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d19b3133f02d1587)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d19b3133f02d1587)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d19b3133f02d1587)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d19b3133f02d1587)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d19b3133f02d1587)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d19b3133f02d1587)]
    fn reference_d19b3133f02d1587(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d19b3133f02d1587"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dbc0f47fc7e1c423(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DBC0F47FC7E1C423,
        GROUP_NAME,
        "count_rust_players_getlocal_dbc0f47fc7e1c423"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dbc0f47fc7e1c423)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dbc0f47fc7e1c423)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dbc0f47fc7e1c423)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dbc0f47fc7e1c423)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dbc0f47fc7e1c423)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dbc0f47fc7e1c423)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dbc0f47fc7e1c423)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dbc0f47fc7e1c423)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dbc0f47fc7e1c423)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dbc0f47fc7e1c423)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dbc0f47fc7e1c423)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dbc0f47fc7e1c423)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dbc0f47fc7e1c423)]
    fn rust_dbc0f47fc7e1c423(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dbc0f47fc7e1c423"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dbc0f47fc7e1c423(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DBC0F47FC7E1C423,
        GROUP_NAME,
        "count_rust_players_getlocal_dbc0f47fc7e1c423"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dbc0f47fc7e1c423)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dbc0f47fc7e1c423)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dbc0f47fc7e1c423)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dbc0f47fc7e1c423)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dbc0f47fc7e1c423)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dbc0f47fc7e1c423)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dbc0f47fc7e1c423)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dbc0f47fc7e1c423)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dbc0f47fc7e1c423)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dbc0f47fc7e1c423)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dbc0f47fc7e1c423)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dbc0f47fc7e1c423)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dbc0f47fc7e1c423)]
    fn reference_dbc0f47fc7e1c423(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dbc0f47fc7e1c423"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e2f0705b66135cdd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E2F0705B66135CDD,
        GROUP_NAME,
        "count_rust_editable_composer_slow_respo_e2f0705b66135cdd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e2f0705b66135cdd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e2f0705b66135cdd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e2f0705b66135cdd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e2f0705b66135cdd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e2f0705b66135cdd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e2f0705b66135cdd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e2f0705b66135cdd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e2f0705b66135cdd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e2f0705b66135cdd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e2f0705b66135cdd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e2f0705b66135cdd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e2f0705b66135cdd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e2f0705b66135cdd)]
    fn rust_e2f0705b66135cdd(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e2f0705b66135cdd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e2f0705b66135cdd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E2F0705B66135CDD,
        GROUP_NAME,
        "count_rust_editable_composer_slow_respo_e2f0705b66135cdd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e2f0705b66135cdd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e2f0705b66135cdd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e2f0705b66135cdd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e2f0705b66135cdd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e2f0705b66135cdd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e2f0705b66135cdd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e2f0705b66135cdd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e2f0705b66135cdd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e2f0705b66135cdd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e2f0705b66135cdd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e2f0705b66135cdd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e2f0705b66135cdd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e2f0705b66135cdd)]
    fn reference_e2f0705b66135cdd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e2f0705b66135cdd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e9bcda6ea40d6532(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E9BCDA6EA40D6532,
        GROUP_NAME,
        "count_rust_long_response_e9bcda6ea40d6532"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e9bcda6ea40d6532)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e9bcda6ea40d6532)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e9bcda6ea40d6532)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e9bcda6ea40d6532)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e9bcda6ea40d6532)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e9bcda6ea40d6532)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e9bcda6ea40d6532)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e9bcda6ea40d6532)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e9bcda6ea40d6532)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e9bcda6ea40d6532)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e9bcda6ea40d6532)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e9bcda6ea40d6532)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e9bcda6ea40d6532)]
    fn rust_e9bcda6ea40d6532(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e9bcda6ea40d6532"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e9bcda6ea40d6532(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E9BCDA6EA40D6532,
        GROUP_NAME,
        "count_rust_long_response_e9bcda6ea40d6532"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e9bcda6ea40d6532)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e9bcda6ea40d6532)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e9bcda6ea40d6532)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e9bcda6ea40d6532)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e9bcda6ea40d6532)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e9bcda6ea40d6532)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e9bcda6ea40d6532)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e9bcda6ea40d6532)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e9bcda6ea40d6532)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e9bcda6ea40d6532)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e9bcda6ea40d6532)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e9bcda6ea40d6532)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e9bcda6ea40d6532)]
    fn reference_e9bcda6ea40d6532(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e9bcda6ea40d6532"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ed67639c1ec67dfc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ED67639C1EC67DFC,
        GROUP_NAME,
        "count_rust_issue_1780_truncated_tool_ed67639c1ec67dfc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ed67639c1ec67dfc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ed67639c1ec67dfc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ed67639c1ec67dfc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ed67639c1ec67dfc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ed67639c1ec67dfc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ed67639c1ec67dfc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ed67639c1ec67dfc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ed67639c1ec67dfc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ed67639c1ec67dfc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ed67639c1ec67dfc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ed67639c1ec67dfc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ed67639c1ec67dfc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ed67639c1ec67dfc)]
    fn rust_ed67639c1ec67dfc(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ed67639c1ec67dfc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ed67639c1ec67dfc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ED67639C1EC67DFC,
        GROUP_NAME,
        "count_rust_issue_1780_truncated_tool_ed67639c1ec67dfc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ed67639c1ec67dfc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ed67639c1ec67dfc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ed67639c1ec67dfc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ed67639c1ec67dfc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ed67639c1ec67dfc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ed67639c1ec67dfc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ed67639c1ec67dfc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ed67639c1ec67dfc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ed67639c1ec67dfc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ed67639c1ec67dfc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ed67639c1ec67dfc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ed67639c1ec67dfc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ed67639c1ec67dfc)]
    fn reference_ed67639c1ec67dfc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ed67639c1ec67dfc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f6ba15d2338e45c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F6BA15D2338E45C1,
        GROUP_NAME,
        "count_rust_exclude_f6ba15d2338e45c1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f6ba15d2338e45c1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f6ba15d2338e45c1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f6ba15d2338e45c1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f6ba15d2338e45c1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f6ba15d2338e45c1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f6ba15d2338e45c1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f6ba15d2338e45c1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f6ba15d2338e45c1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f6ba15d2338e45c1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f6ba15d2338e45c1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f6ba15d2338e45c1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f6ba15d2338e45c1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f6ba15d2338e45c1)]
    fn rust_f6ba15d2338e45c1(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f6ba15d2338e45c1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f6ba15d2338e45c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F6BA15D2338E45C1,
        GROUP_NAME,
        "count_rust_exclude_f6ba15d2338e45c1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f6ba15d2338e45c1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f6ba15d2338e45c1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f6ba15d2338e45c1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f6ba15d2338e45c1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f6ba15d2338e45c1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f6ba15d2338e45c1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f6ba15d2338e45c1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f6ba15d2338e45c1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f6ba15d2338e45c1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f6ba15d2338e45c1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f6ba15d2338e45c1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f6ba15d2338e45c1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f6ba15d2338e45c1)]
    fn reference_f6ba15d2338e45c1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f6ba15d2338e45c1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fa2874029f053841(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FA2874029F053841,
        GROUP_NAME,
        "count_rust_create_a_google_calendar_fa2874029f053841"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fa2874029f053841)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fa2874029f053841)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fa2874029f053841)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fa2874029f053841)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fa2874029f053841)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fa2874029f053841)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fa2874029f053841)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fa2874029f053841)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fa2874029f053841)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fa2874029f053841)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fa2874029f053841)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fa2874029f053841)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fa2874029f053841)]
    fn rust_fa2874029f053841(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fa2874029f053841"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fa2874029f053841(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FA2874029F053841,
        GROUP_NAME,
        "count_rust_create_a_google_calendar_fa2874029f053841"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fa2874029f053841)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fa2874029f053841)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fa2874029f053841)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fa2874029f053841)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fa2874029f053841)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fa2874029f053841)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fa2874029f053841)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fa2874029f053841)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fa2874029f053841)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fa2874029f053841)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fa2874029f053841)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fa2874029f053841)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fa2874029f053841)]
    fn reference_fa2874029f053841(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fa2874029f053841"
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
                criterion::BenchmarkId::new(RUST_A0B26EF7C6B395AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a0b26ef7c6b395aa(regime);
                    bencher.iter(|| rust_a0b26ef7c6b395aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A0B26EF7C6B395AA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a0b26ef7c6b395aa(regime);
                    bencher.iter(|| reference_a0b26ef7c6b395aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A875A76036830AD9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a875a76036830ad9(regime);
                    bencher.iter(|| rust_a875a76036830ad9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A875A76036830AD9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a875a76036830ad9(regime);
                    bencher.iter(|| reference_a875a76036830ad9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AF63A14C8601884B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_af63a14c8601884b(regime);
                    bencher.iter(|| rust_af63a14c8601884b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF63A14C8601884B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af63a14c8601884b(regime);
                    bencher.iter(|| reference_af63a14c8601884b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AF63B74C8601ADAD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_af63b74c8601adad(regime);
                    bencher.iter(|| rust_af63b74c8601adad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF63B74C8601ADAD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af63b74c8601adad(regime);
                    bencher.iter(|| reference_af63b74c8601adad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AF63DF4C8601F1A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_af63df4c8601f1a5(regime);
                    bencher.iter(|| rust_af63df4c8601f1a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF63DF4C8601F1A5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af63df4c8601f1a5(regime);
                    bencher.iter(|| reference_af63df4c8601f1a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B047050ADAEC12EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b047050adaec12ea(regime);
                    bencher.iter(|| rust_b047050adaec12ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B047050ADAEC12EA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b047050adaec12ea(regime);
                    bencher.iter(|| reference_b047050adaec12ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B44A05FD670F6CDD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b44a05fd670f6cdd(regime);
                    bencher.iter(|| rust_b44a05fd670f6cdd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B44A05FD670F6CDD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b44a05fd670f6cdd(regime);
                    bencher.iter(|| reference_b44a05fd670f6cdd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B946981CF852E82C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b946981cf852e82c(regime);
                    bencher.iter(|| rust_b946981cf852e82c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B946981CF852E82C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b946981cf852e82c(regime);
                    bencher.iter(|| reference_b946981cf852e82c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BA5BA3DC8A36D4C1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ba5ba3dc8a36d4c1(regime);
                    bencher.iter(|| rust_ba5ba3dc8a36d4c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BA5BA3DC8A36D4C1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ba5ba3dc8a36d4c1(regime);
                    bencher.iter(|| reference_ba5ba3dc8a36d4c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C1B5BF74BAADD2C1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c1b5bf74baadd2c1(regime);
                    bencher.iter(|| rust_c1b5bf74baadd2c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C1B5BF74BAADD2C1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c1b5bf74baadd2c1(regime);
                    bencher.iter(|| reference_c1b5bf74baadd2c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C59F435C288BB5A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c59f435c288bb5a7(regime);
                    bencher.iter(|| rust_c59f435c288bb5a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C59F435C288BB5A7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c59f435c288bb5a7(regime);
                    bencher.iter(|| reference_c59f435c288bb5a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C69E1EA4F0632B23.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c69e1ea4f0632b23(regime);
                    bencher.iter(|| rust_c69e1ea4f0632b23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C69E1EA4F0632B23.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c69e1ea4f0632b23(regime);
                    bencher.iter(|| reference_c69e1ea4f0632b23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C79AF39B4DD836C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c79af39b4dd836c7(regime);
                    bencher.iter(|| rust_c79af39b4dd836c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C79AF39B4DD836C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c79af39b4dd836c7(regime);
                    bencher.iter(|| reference_c79af39b4dd836c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CCA173A042003687.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cca173a042003687(regime);
                    bencher.iter(|| rust_cca173a042003687(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CCA173A042003687.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cca173a042003687(regime);
                    bencher.iter(|| reference_cca173a042003687(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D19B3133F02D1587.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d19b3133f02d1587(regime);
                    bencher.iter(|| rust_d19b3133f02d1587(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D19B3133F02D1587.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d19b3133f02d1587(regime);
                    bencher.iter(|| reference_d19b3133f02d1587(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DBC0F47FC7E1C423.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dbc0f47fc7e1c423(regime);
                    bencher.iter(|| rust_dbc0f47fc7e1c423(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DBC0F47FC7E1C423.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dbc0f47fc7e1c423(regime);
                    bencher.iter(|| reference_dbc0f47fc7e1c423(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E2F0705B66135CDD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e2f0705b66135cdd(regime);
                    bencher.iter(|| rust_e2f0705b66135cdd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E2F0705B66135CDD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e2f0705b66135cdd(regime);
                    bencher.iter(|| reference_e2f0705b66135cdd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E9BCDA6EA40D6532.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e9bcda6ea40d6532(regime);
                    bencher.iter(|| rust_e9bcda6ea40d6532(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E9BCDA6EA40D6532.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e9bcda6ea40d6532(regime);
                    bencher.iter(|| reference_e9bcda6ea40d6532(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ED67639C1EC67DFC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ed67639c1ec67dfc(regime);
                    bencher.iter(|| rust_ed67639c1ec67dfc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ED67639C1EC67DFC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ed67639c1ec67dfc(regime);
                    bencher.iter(|| reference_ed67639c1ec67dfc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F6BA15D2338E45C1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f6ba15d2338e45c1(regime);
                    bencher.iter(|| rust_f6ba15d2338e45c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F6BA15D2338E45C1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f6ba15d2338e45c1(regime);
                    bencher.iter(|| reference_f6ba15d2338e45c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FA2874029F053841.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fa2874029f053841(regime);
                    bencher.iter(|| rust_fa2874029f053841(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FA2874029F053841.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fa2874029f053841(regime);
                    bencher.iter(|| reference_fa2874029f053841(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_A0B26EF7C6B395AA , REFERENCE_A0B26EF7C6B395AA , RUST_A875A76036830AD9 , REFERENCE_A875A76036830AD9 , RUST_AF63A14C8601884B , REFERENCE_AF63A14C8601884B , RUST_AF63B74C8601ADAD , REFERENCE_AF63B74C8601ADAD , RUST_AF63DF4C8601F1A5 , REFERENCE_AF63DF4C8601F1A5 , RUST_B047050ADAEC12EA , REFERENCE_B047050ADAEC12EA , RUST_B44A05FD670F6CDD , REFERENCE_B44A05FD670F6CDD , RUST_B946981CF852E82C , REFERENCE_B946981CF852E82C , RUST_BA5BA3DC8A36D4C1 , REFERENCE_BA5BA3DC8A36D4C1 , RUST_C1B5BF74BAADD2C1 , REFERENCE_C1B5BF74BAADD2C1 , RUST_C59F435C288BB5A7 , REFERENCE_C59F435C288BB5A7 , RUST_C69E1EA4F0632B23 , REFERENCE_C69E1EA4F0632B23 , RUST_C79AF39B4DD836C7 , REFERENCE_C79AF39B4DD836C7 , RUST_CCA173A042003687 , REFERENCE_CCA173A042003687 , RUST_D19B3133F02D1587 , REFERENCE_D19B3133F02D1587 , RUST_DBC0F47FC7E1C423 , REFERENCE_DBC0F47FC7E1C423 , RUST_E2F0705B66135CDD , REFERENCE_E2F0705B66135CDD , RUST_E9BCDA6EA40D6532 , REFERENCE_E9BCDA6EA40D6532 , RUST_ED67639C1EC67DFC , REFERENCE_ED67639C1EC67DFC , RUST_F6BA15D2338E45C1 , REFERENCE_F6BA15D2338E45C1 , RUST_FA2874029F053841 , REFERENCE_FA2874029F053841] , } , } ,);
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
