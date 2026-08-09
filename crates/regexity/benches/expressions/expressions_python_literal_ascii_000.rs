//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_literal_ascii_000";
regexity::regex!(Native0, "Username", dialect = Python);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "Username", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "reborn mixed internal external tools",
    dialect = Python
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "reborn mixed internal external tools",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "\\[CANARY-WORKFLOW-NL-UPDATE\\]", dialect = Python);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\[CANARY-WORKFLOW-NL-UPDATE\\]", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "IRONCLAW_ATTACHMENT_MARKER_4644", dialect = Python);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "IRONCLAW_ATTACHMENT_MARKER_4644", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "loop forever", dialect = Python);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "loop forever", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "ascii renderer and market data", dialect = Python);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "ascii renderer and market data", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\[CANARY-WORKFLOW-CAL-LIST\\]", dialect = Python);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\[CANARY-WORKFLOW-CAL-LIST\\]", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "DEVICE_DT_INST_DEFINE", dialect = Python);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "DEVICE_DT_INST_DEFINE", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "reborn parallel echo and time", dialect = Python);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "reborn parallel echo and time", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "hacker news tool", dialect = Python);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "hacker news tool", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "reborn external tool failure", dialect = Python);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "reborn external tool failure", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "Tool `github` returned:", dialect = Python);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "Tool `github` returned:", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "upload a google drive file titled",
    dialect = Python
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "upload a google drive file titled", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "search intent", dialect = Python);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "search intent", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "Error<string>", dialect = Python);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "Error<string>", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "reborn external tool result read",
    dialect = Python
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "reborn external tool result read", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "loop until cap", dialect = Python);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "loop until cap", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "getWalking\\(\\)", dialect = Python);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "getWalking\\(\\)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "\\[CANARY-WORKFLOW-SHEET-APPEND\\]",
    dialect = Python
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\[CANARY-WORKFLOW-SHEET-APPEND\\]", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "getBank\\(\\)", dialect = Python);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "getBank\\(\\)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "reborn external tool loop", dialect = Python);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "reborn external tool loop", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "beck", dialect = Python);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "beck", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "\\[CANARY-WORKFLOW-NL-CREATE\\]",
    dialect = Python
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\[CANARY-WORKFLOW-NL-CREATE\\]", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "Tool `notion_notion_search` returned:",
    dialect = Python
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "Tool `notion_notion_search` returned:",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "getInventory\\(\\)", dialect = Python);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "getInventory\\(\\)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "list owner routines", dialect = Python);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "list owner routines", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "reborn install github for auth gate",
    dialect = Python
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "reborn install github for auth gate",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "\\[CANARY-WORKFLOW-HN-FETCH\\]", dialect = Python);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\[CANARY-WORKFLOW-HN-FETCH\\]", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "empty routine response", dialect = Python);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "empty routine response", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "issue 1780 tool failure", dialect = Python);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "issue 1780 tool failure", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "issue 1780 loop forever", dialect = Python);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "issue 1780 loop forever", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "link test", dialect = Python);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "link test", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 15278usize,
        id: "03f42eea72154959",
        pattern: "Username",
        engine: "Python re",
        url: "https://github.com/EliteaAI/elitea-testing-public/blob/79229aea3899056aae461ded07e4e91dc4418007/automation/tests/ui/toolkits/test_toolkit_parameterized.py#L760",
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
        index: 15187usize,
        id: "072c000bf9041f9b",
        pattern: "reborn mixed internal external tools",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L146",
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
        index: 15235usize,
        id: "0e6670ff1e34da20",
        pattern: "\\[CANARY-WORKFLOW-NL-UPDATE\\]",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L413",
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
        index: 15200usize,
        id: "18a5d9dfaf66e87e",
        pattern: "IRONCLAW_ATTACHMENT_MARKER_4644",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L35",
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
        index: 15257usize,
        id: "1b527396179306a4",
        pattern: "loop forever",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L810",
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
        index: 15225usize,
        id: "1c9c0654bd5fc25e",
        pattern: "ascii renderer and market data",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L245",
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
        index: 15237usize,
        id: "25f3ebedd4bede81",
        pattern: "\\[CANARY-WORKFLOW-CAL-LIST\\]",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L465",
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
        index: 15580usize,
        id: "28035ccbf4a1c209",
        pattern: "DEVICE_DT_INST_DEFINE",
        engine: "Python re",
        url: "https://github.com/alifsemi/zephyr_alif/blob/260519829a2cafad9ebde2e1061ff2dacb082bc0/doc/_scripts/gen_devicetree_rest.py#L254",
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
        index: 15220usize,
        id: "2d5173f1a4c91c8b",
        pattern: "reborn parallel echo and time",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L208",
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
        index: 15227usize,
        id: "310c111f11ec1cf4",
        pattern: "hacker news tool",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L258",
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
        index: 15185usize,
        id: "3e58aa00465f5442",
        pattern: "reborn external tool failure",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L138",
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
        index: 15212usize,
        id: "40da1c3001b50bdb",
        pattern: "Tool `github` returned:",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L89",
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
        index: 15191usize,
        id: "459db87ab49112e2",
        pattern: "upload a google drive file titled",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L164",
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
        index: 15219usize,
        id: "5893b2976d2c4329",
        pattern: "search intent",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L110",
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
        index: 15492usize,
        id: "5ac137fa439d8e14",
        pattern: "Error<string>",
        engine: "Python re",
        url: "https://github.com/causa-prima/mahl/blob/a60fe83defa9c0aca85ee8a990cc1e97c5bd896f/.claude/hooks/checks/primitives.py#L51",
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
        index: 15186usize,
        id: "5f37b9144aa42a1f",
        pattern: "reborn external tool result read",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L142",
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
        index: 15232usize,
        id: "66481fc0458e42a7",
        pattern: "loop until cap",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L378",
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
        index: 15393usize,
        id: "68a1f3a61b11e801",
        pattern: "getWalking\\(\\)",
        engine: "Python re",
        url: "https://github.com/ProxyLandLLC/Dreambot-MCP-w-Best-Practices-4.0-API/blob/85b11808fc925f47958a31f503147c591ccb3538/tests/validation/test_java_syntax.py#L29",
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
        index: 15236usize,
        id: "69ef414696a97148",
        pattern: "\\[CANARY-WORKFLOW-SHEET-APPEND\\]",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L431",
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
        index: 15391usize,
        id: "6d271369274ddd72",
        pattern: "getBank\\(\\)",
        engine: "Python re",
        url: "https://github.com/ProxyLandLLC/Dreambot-MCP-w-Best-Practices-4.0-API/blob/85b11808fc925f47958a31f503147c591ccb3538/tests/validation/test_java_syntax.py#L27",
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
        index: 15184usize,
        id: "70e9d7eab979498e",
        pattern: "reborn external tool loop",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L134",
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
        index: 14956usize,
        id: "75ed539b95149096",
        pattern: "beck",
        engine: "Python re",
        url: "https://github.com/1Danish-00/CompressorBot/blob/736029df9f2862d84fdc67bff78881a44a678d06/start.py#L99",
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
        index: 15234usize,
        id: "778c6576473b7691",
        pattern: "\\[CANARY-WORKFLOW-NL-CREATE\\]",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L396",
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
        index: 15213usize,
        id: "77fe7f9f535172b2",
        pattern: "Tool `notion_notion_search` returned:",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L93",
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
        index: 15392usize,
        id: "7e44662111467d66",
        pattern: "getInventory\\(\\)",
        engine: "Python re",
        url: "https://github.com/ProxyLandLLC/Dreambot-MCP-w-Best-Practices-4.0-API/blob/85b11808fc925f47958a31f503147c591ccb3538/tests/validation/test_java_syntax.py#L28",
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
        index: 15254usize,
        id: "87c5736282b31dab",
        pattern: "list owner routines",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L781",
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
        index: 15229usize,
        id: "963d29b72d802735",
        pattern: "reborn install github for auth gate",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L331",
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
        index: 15238usize,
        id: "9708c8ba8f30c11d",
        pattern: "\\[CANARY-WORKFLOW-HN-FETCH\\]",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L514",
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
        index: 15199usize,
        id: "9c8fa338cea231d9",
        pattern: "empty routine response",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L30",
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
        index: 15179usize,
        id: "9d1abe63b912ebb0",
        pattern: "issue 1780 tool failure",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L126",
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
        index: 15182usize,
        id: "a030dd07acba650d",
        pattern: "issue 1780 loop forever",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L132",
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
        index: 15201usize,
        id: "a0a5b9c76b83115f",
        pattern: "link test",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L40",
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
    fn setup_rust_03f42eea72154959(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_03F42EEA72154959,
        GROUP_NAME,
        "count_rust_username_03f42eea72154959"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_03f42eea72154959)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_03f42eea72154959)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_03f42eea72154959)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_03f42eea72154959)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_03f42eea72154959)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_03f42eea72154959)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_03f42eea72154959)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_03f42eea72154959)]
    #[bench::space_run(args = (8usize), setup = setup_rust_03f42eea72154959)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_03f42eea72154959)]
    #[bench::alternating(args = (10usize), setup = setup_rust_03f42eea72154959)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_03f42eea72154959)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_03f42eea72154959)]
    fn rust_03f42eea72154959(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_03f42eea72154959"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_03f42eea72154959(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_03F42EEA72154959,
        GROUP_NAME,
        "count_rust_username_03f42eea72154959"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_03f42eea72154959)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_03f42eea72154959)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_03f42eea72154959)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_03f42eea72154959)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_03f42eea72154959)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_03f42eea72154959)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_03f42eea72154959)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_03f42eea72154959)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_03f42eea72154959)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_03f42eea72154959)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_03f42eea72154959)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_03f42eea72154959)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_03f42eea72154959)]
    fn reference_03f42eea72154959(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_03f42eea72154959"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_072c000bf9041f9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_072C000BF9041F9B,
        GROUP_NAME,
        "count_rust_reborn_mixed_internal_extern_072c000bf9041f9b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_072c000bf9041f9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_072c000bf9041f9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_072c000bf9041f9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_072c000bf9041f9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_072c000bf9041f9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_072c000bf9041f9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_072c000bf9041f9b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_072c000bf9041f9b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_072c000bf9041f9b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_072c000bf9041f9b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_072c000bf9041f9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_072c000bf9041f9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_072c000bf9041f9b)]
    fn rust_072c000bf9041f9b(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_072c000bf9041f9b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_072c000bf9041f9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_072C000BF9041F9B,
        GROUP_NAME,
        "count_rust_reborn_mixed_internal_extern_072c000bf9041f9b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_072c000bf9041f9b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_072c000bf9041f9b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_072c000bf9041f9b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_072c000bf9041f9b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_072c000bf9041f9b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_072c000bf9041f9b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_072c000bf9041f9b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_072c000bf9041f9b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_072c000bf9041f9b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_072c000bf9041f9b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_072c000bf9041f9b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_072c000bf9041f9b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_072c000bf9041f9b)]
    fn reference_072c000bf9041f9b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_072c000bf9041f9b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0e6670ff1e34da20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0E6670FF1E34DA20,
        GROUP_NAME,
        "count_rust_canary_workflow_nl_update_0e6670ff1e34da20"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0e6670ff1e34da20)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0e6670ff1e34da20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0e6670ff1e34da20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0e6670ff1e34da20)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0e6670ff1e34da20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0e6670ff1e34da20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0e6670ff1e34da20)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0e6670ff1e34da20)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0e6670ff1e34da20)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0e6670ff1e34da20)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0e6670ff1e34da20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0e6670ff1e34da20)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0e6670ff1e34da20)]
    fn rust_0e6670ff1e34da20(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0e6670ff1e34da20"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0e6670ff1e34da20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0E6670FF1E34DA20,
        GROUP_NAME,
        "count_rust_canary_workflow_nl_update_0e6670ff1e34da20"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0e6670ff1e34da20)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0e6670ff1e34da20)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0e6670ff1e34da20)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0e6670ff1e34da20)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0e6670ff1e34da20)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0e6670ff1e34da20)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0e6670ff1e34da20)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0e6670ff1e34da20)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0e6670ff1e34da20)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0e6670ff1e34da20)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0e6670ff1e34da20)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0e6670ff1e34da20)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0e6670ff1e34da20)]
    fn reference_0e6670ff1e34da20(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0e6670ff1e34da20"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_18a5d9dfaf66e87e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_18A5D9DFAF66E87E,
        GROUP_NAME,
        "count_rust_ironclaw_attachment_marker_4_18a5d9dfaf66e87e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_18a5d9dfaf66e87e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_18a5d9dfaf66e87e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_18a5d9dfaf66e87e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_18a5d9dfaf66e87e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_18a5d9dfaf66e87e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_18a5d9dfaf66e87e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_18a5d9dfaf66e87e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_18a5d9dfaf66e87e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_18a5d9dfaf66e87e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_18a5d9dfaf66e87e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_18a5d9dfaf66e87e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_18a5d9dfaf66e87e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_18a5d9dfaf66e87e)]
    fn rust_18a5d9dfaf66e87e(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_18a5d9dfaf66e87e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_18a5d9dfaf66e87e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_18A5D9DFAF66E87E,
        GROUP_NAME,
        "count_rust_ironclaw_attachment_marker_4_18a5d9dfaf66e87e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_18a5d9dfaf66e87e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_18a5d9dfaf66e87e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_18a5d9dfaf66e87e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_18a5d9dfaf66e87e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_18a5d9dfaf66e87e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_18a5d9dfaf66e87e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_18a5d9dfaf66e87e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_18a5d9dfaf66e87e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_18a5d9dfaf66e87e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_18a5d9dfaf66e87e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_18a5d9dfaf66e87e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_18a5d9dfaf66e87e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_18a5d9dfaf66e87e)]
    fn reference_18a5d9dfaf66e87e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_18a5d9dfaf66e87e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b527396179306a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1B527396179306A4,
        GROUP_NAME,
        "count_rust_loop_forever_1b527396179306a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1b527396179306a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b527396179306a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b527396179306a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b527396179306a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b527396179306a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b527396179306a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b527396179306a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b527396179306a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b527396179306a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b527396179306a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b527396179306a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b527396179306a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b527396179306a4)]
    fn rust_1b527396179306a4(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b527396179306a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b527396179306a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B527396179306A4,
        GROUP_NAME,
        "count_rust_loop_forever_1b527396179306a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b527396179306a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b527396179306a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b527396179306a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b527396179306a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b527396179306a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b527396179306a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b527396179306a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b527396179306a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b527396179306a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b527396179306a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b527396179306a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b527396179306a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b527396179306a4)]
    fn reference_1b527396179306a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b527396179306a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1c9c0654bd5fc25e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1C9C0654BD5FC25E,
        GROUP_NAME,
        "count_rust_ascii_renderer_and_market_1c9c0654bd5fc25e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1c9c0654bd5fc25e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1c9c0654bd5fc25e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1c9c0654bd5fc25e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1c9c0654bd5fc25e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1c9c0654bd5fc25e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1c9c0654bd5fc25e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1c9c0654bd5fc25e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1c9c0654bd5fc25e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1c9c0654bd5fc25e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1c9c0654bd5fc25e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1c9c0654bd5fc25e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1c9c0654bd5fc25e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1c9c0654bd5fc25e)]
    fn rust_1c9c0654bd5fc25e(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1c9c0654bd5fc25e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1c9c0654bd5fc25e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1C9C0654BD5FC25E,
        GROUP_NAME,
        "count_rust_ascii_renderer_and_market_1c9c0654bd5fc25e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1c9c0654bd5fc25e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1c9c0654bd5fc25e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1c9c0654bd5fc25e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1c9c0654bd5fc25e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1c9c0654bd5fc25e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1c9c0654bd5fc25e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1c9c0654bd5fc25e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1c9c0654bd5fc25e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1c9c0654bd5fc25e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1c9c0654bd5fc25e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1c9c0654bd5fc25e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1c9c0654bd5fc25e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1c9c0654bd5fc25e)]
    fn reference_1c9c0654bd5fc25e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1c9c0654bd5fc25e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_25f3ebedd4bede81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_25F3EBEDD4BEDE81,
        GROUP_NAME,
        "count_rust_canary_workflow_cal_list_25f3ebedd4bede81"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_25f3ebedd4bede81)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_25f3ebedd4bede81)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_25f3ebedd4bede81)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_25f3ebedd4bede81)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_25f3ebedd4bede81)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_25f3ebedd4bede81)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_25f3ebedd4bede81)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_25f3ebedd4bede81)]
    #[bench::space_run(args = (8usize), setup = setup_rust_25f3ebedd4bede81)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_25f3ebedd4bede81)]
    #[bench::alternating(args = (10usize), setup = setup_rust_25f3ebedd4bede81)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_25f3ebedd4bede81)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_25f3ebedd4bede81)]
    fn rust_25f3ebedd4bede81(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_25f3ebedd4bede81"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_25f3ebedd4bede81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_25F3EBEDD4BEDE81,
        GROUP_NAME,
        "count_rust_canary_workflow_cal_list_25f3ebedd4bede81"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_25f3ebedd4bede81)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_25f3ebedd4bede81)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_25f3ebedd4bede81)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_25f3ebedd4bede81)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_25f3ebedd4bede81)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_25f3ebedd4bede81)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_25f3ebedd4bede81)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_25f3ebedd4bede81)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_25f3ebedd4bede81)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_25f3ebedd4bede81)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_25f3ebedd4bede81)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_25f3ebedd4bede81)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_25f3ebedd4bede81)]
    fn reference_25f3ebedd4bede81(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_25f3ebedd4bede81"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_28035ccbf4a1c209(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_28035CCBF4A1C209,
        GROUP_NAME,
        "count_rust_device_dt_inst_define_28035ccbf4a1c209"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_28035ccbf4a1c209)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_28035ccbf4a1c209)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_28035ccbf4a1c209)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_28035ccbf4a1c209)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_28035ccbf4a1c209)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_28035ccbf4a1c209)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_28035ccbf4a1c209)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_28035ccbf4a1c209)]
    #[bench::space_run(args = (8usize), setup = setup_rust_28035ccbf4a1c209)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_28035ccbf4a1c209)]
    #[bench::alternating(args = (10usize), setup = setup_rust_28035ccbf4a1c209)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_28035ccbf4a1c209)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_28035ccbf4a1c209)]
    fn rust_28035ccbf4a1c209(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_28035ccbf4a1c209"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_28035ccbf4a1c209(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_28035CCBF4A1C209,
        GROUP_NAME,
        "count_rust_device_dt_inst_define_28035ccbf4a1c209"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_28035ccbf4a1c209)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_28035ccbf4a1c209)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_28035ccbf4a1c209)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_28035ccbf4a1c209)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_28035ccbf4a1c209)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_28035ccbf4a1c209)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_28035ccbf4a1c209)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_28035ccbf4a1c209)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_28035ccbf4a1c209)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_28035ccbf4a1c209)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_28035ccbf4a1c209)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_28035ccbf4a1c209)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_28035ccbf4a1c209)]
    fn reference_28035ccbf4a1c209(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_28035ccbf4a1c209"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2d5173f1a4c91c8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2D5173F1A4C91C8B,
        GROUP_NAME,
        "count_rust_reborn_parallel_echo_and_2d5173f1a4c91c8b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2d5173f1a4c91c8b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2d5173f1a4c91c8b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2d5173f1a4c91c8b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2d5173f1a4c91c8b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2d5173f1a4c91c8b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2d5173f1a4c91c8b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2d5173f1a4c91c8b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2d5173f1a4c91c8b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2d5173f1a4c91c8b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2d5173f1a4c91c8b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2d5173f1a4c91c8b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2d5173f1a4c91c8b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2d5173f1a4c91c8b)]
    fn rust_2d5173f1a4c91c8b(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2d5173f1a4c91c8b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2d5173f1a4c91c8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2D5173F1A4C91C8B,
        GROUP_NAME,
        "count_rust_reborn_parallel_echo_and_2d5173f1a4c91c8b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2d5173f1a4c91c8b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2d5173f1a4c91c8b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2d5173f1a4c91c8b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2d5173f1a4c91c8b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2d5173f1a4c91c8b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2d5173f1a4c91c8b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2d5173f1a4c91c8b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2d5173f1a4c91c8b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2d5173f1a4c91c8b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2d5173f1a4c91c8b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2d5173f1a4c91c8b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2d5173f1a4c91c8b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2d5173f1a4c91c8b)]
    fn reference_2d5173f1a4c91c8b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2d5173f1a4c91c8b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_310c111f11ec1cf4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_310C111F11EC1CF4,
        GROUP_NAME,
        "count_rust_hacker_news_tool_310c111f11ec1cf4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_310c111f11ec1cf4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_310c111f11ec1cf4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_310c111f11ec1cf4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_310c111f11ec1cf4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_310c111f11ec1cf4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_310c111f11ec1cf4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_310c111f11ec1cf4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_310c111f11ec1cf4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_310c111f11ec1cf4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_310c111f11ec1cf4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_310c111f11ec1cf4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_310c111f11ec1cf4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_310c111f11ec1cf4)]
    fn rust_310c111f11ec1cf4(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_310c111f11ec1cf4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_310c111f11ec1cf4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_310C111F11EC1CF4,
        GROUP_NAME,
        "count_rust_hacker_news_tool_310c111f11ec1cf4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_310c111f11ec1cf4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_310c111f11ec1cf4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_310c111f11ec1cf4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_310c111f11ec1cf4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_310c111f11ec1cf4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_310c111f11ec1cf4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_310c111f11ec1cf4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_310c111f11ec1cf4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_310c111f11ec1cf4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_310c111f11ec1cf4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_310c111f11ec1cf4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_310c111f11ec1cf4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_310c111f11ec1cf4)]
    fn reference_310c111f11ec1cf4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_310c111f11ec1cf4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3e58aa00465f5442(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3E58AA00465F5442,
        GROUP_NAME,
        "count_rust_reborn_external_tool_failure_3e58aa00465f5442"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3e58aa00465f5442)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3e58aa00465f5442)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3e58aa00465f5442)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3e58aa00465f5442)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3e58aa00465f5442)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3e58aa00465f5442)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3e58aa00465f5442)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3e58aa00465f5442)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3e58aa00465f5442)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3e58aa00465f5442)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3e58aa00465f5442)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3e58aa00465f5442)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3e58aa00465f5442)]
    fn rust_3e58aa00465f5442(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3e58aa00465f5442"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3e58aa00465f5442(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3E58AA00465F5442,
        GROUP_NAME,
        "count_rust_reborn_external_tool_failure_3e58aa00465f5442"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3e58aa00465f5442)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3e58aa00465f5442)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3e58aa00465f5442)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3e58aa00465f5442)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3e58aa00465f5442)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3e58aa00465f5442)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3e58aa00465f5442)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3e58aa00465f5442)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3e58aa00465f5442)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3e58aa00465f5442)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3e58aa00465f5442)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3e58aa00465f5442)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3e58aa00465f5442)]
    fn reference_3e58aa00465f5442(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3e58aa00465f5442"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_40da1c3001b50bdb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_40DA1C3001B50BDB,
        GROUP_NAME,
        "count_rust_tool_github_returned_40da1c3001b50bdb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_40da1c3001b50bdb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_40da1c3001b50bdb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_40da1c3001b50bdb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_40da1c3001b50bdb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_40da1c3001b50bdb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_40da1c3001b50bdb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_40da1c3001b50bdb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_40da1c3001b50bdb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_40da1c3001b50bdb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_40da1c3001b50bdb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_40da1c3001b50bdb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_40da1c3001b50bdb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_40da1c3001b50bdb)]
    fn rust_40da1c3001b50bdb(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_40da1c3001b50bdb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_40da1c3001b50bdb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_40DA1C3001B50BDB,
        GROUP_NAME,
        "count_rust_tool_github_returned_40da1c3001b50bdb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_40da1c3001b50bdb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_40da1c3001b50bdb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_40da1c3001b50bdb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_40da1c3001b50bdb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_40da1c3001b50bdb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_40da1c3001b50bdb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_40da1c3001b50bdb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_40da1c3001b50bdb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_40da1c3001b50bdb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_40da1c3001b50bdb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_40da1c3001b50bdb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_40da1c3001b50bdb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_40da1c3001b50bdb)]
    fn reference_40da1c3001b50bdb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_40da1c3001b50bdb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_459db87ab49112e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_459DB87AB49112E2,
        GROUP_NAME,
        "count_rust_upload_a_google_drive_459db87ab49112e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_459db87ab49112e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_459db87ab49112e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_459db87ab49112e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_459db87ab49112e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_459db87ab49112e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_459db87ab49112e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_459db87ab49112e2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_459db87ab49112e2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_459db87ab49112e2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_459db87ab49112e2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_459db87ab49112e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_459db87ab49112e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_459db87ab49112e2)]
    fn rust_459db87ab49112e2(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_459db87ab49112e2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_459db87ab49112e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_459DB87AB49112E2,
        GROUP_NAME,
        "count_rust_upload_a_google_drive_459db87ab49112e2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_459db87ab49112e2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_459db87ab49112e2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_459db87ab49112e2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_459db87ab49112e2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_459db87ab49112e2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_459db87ab49112e2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_459db87ab49112e2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_459db87ab49112e2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_459db87ab49112e2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_459db87ab49112e2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_459db87ab49112e2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_459db87ab49112e2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_459db87ab49112e2)]
    fn reference_459db87ab49112e2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_459db87ab49112e2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5893b2976d2c4329(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5893B2976D2C4329,
        GROUP_NAME,
        "count_rust_search_intent_5893b2976d2c4329"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5893b2976d2c4329)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5893b2976d2c4329)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5893b2976d2c4329)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5893b2976d2c4329)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5893b2976d2c4329)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5893b2976d2c4329)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5893b2976d2c4329)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5893b2976d2c4329)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5893b2976d2c4329)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5893b2976d2c4329)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5893b2976d2c4329)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5893b2976d2c4329)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5893b2976d2c4329)]
    fn rust_5893b2976d2c4329(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5893b2976d2c4329"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5893b2976d2c4329(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5893B2976D2C4329,
        GROUP_NAME,
        "count_rust_search_intent_5893b2976d2c4329"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5893b2976d2c4329)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5893b2976d2c4329)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5893b2976d2c4329)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5893b2976d2c4329)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5893b2976d2c4329)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5893b2976d2c4329)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5893b2976d2c4329)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5893b2976d2c4329)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5893b2976d2c4329)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5893b2976d2c4329)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5893b2976d2c4329)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5893b2976d2c4329)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5893b2976d2c4329)]
    fn reference_5893b2976d2c4329(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5893b2976d2c4329"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5ac137fa439d8e14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5AC137FA439D8E14,
        GROUP_NAME,
        "count_rust_error_string_5ac137fa439d8e14"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5ac137fa439d8e14)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5ac137fa439d8e14)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5ac137fa439d8e14)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5ac137fa439d8e14)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5ac137fa439d8e14)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5ac137fa439d8e14)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5ac137fa439d8e14)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5ac137fa439d8e14)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5ac137fa439d8e14)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5ac137fa439d8e14)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5ac137fa439d8e14)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5ac137fa439d8e14)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5ac137fa439d8e14)]
    fn rust_5ac137fa439d8e14(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5ac137fa439d8e14"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5ac137fa439d8e14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5AC137FA439D8E14,
        GROUP_NAME,
        "count_rust_error_string_5ac137fa439d8e14"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5ac137fa439d8e14)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5ac137fa439d8e14)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5ac137fa439d8e14)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5ac137fa439d8e14)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5ac137fa439d8e14)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5ac137fa439d8e14)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5ac137fa439d8e14)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5ac137fa439d8e14)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5ac137fa439d8e14)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5ac137fa439d8e14)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5ac137fa439d8e14)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5ac137fa439d8e14)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5ac137fa439d8e14)]
    fn reference_5ac137fa439d8e14(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5ac137fa439d8e14"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5f37b9144aa42a1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5F37B9144AA42A1F,
        GROUP_NAME,
        "count_rust_reborn_external_tool_result_5f37b9144aa42a1f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5f37b9144aa42a1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5f37b9144aa42a1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5f37b9144aa42a1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5f37b9144aa42a1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5f37b9144aa42a1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5f37b9144aa42a1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5f37b9144aa42a1f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5f37b9144aa42a1f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5f37b9144aa42a1f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5f37b9144aa42a1f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5f37b9144aa42a1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5f37b9144aa42a1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5f37b9144aa42a1f)]
    fn rust_5f37b9144aa42a1f(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5f37b9144aa42a1f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5f37b9144aa42a1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5F37B9144AA42A1F,
        GROUP_NAME,
        "count_rust_reborn_external_tool_result_5f37b9144aa42a1f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5f37b9144aa42a1f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5f37b9144aa42a1f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5f37b9144aa42a1f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5f37b9144aa42a1f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5f37b9144aa42a1f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5f37b9144aa42a1f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5f37b9144aa42a1f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5f37b9144aa42a1f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5f37b9144aa42a1f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5f37b9144aa42a1f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5f37b9144aa42a1f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5f37b9144aa42a1f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5f37b9144aa42a1f)]
    fn reference_5f37b9144aa42a1f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5f37b9144aa42a1f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_66481fc0458e42a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_66481FC0458E42A7,
        GROUP_NAME,
        "count_rust_loop_until_cap_66481fc0458e42a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_66481fc0458e42a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_66481fc0458e42a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_66481fc0458e42a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_66481fc0458e42a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_66481fc0458e42a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_66481fc0458e42a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_66481fc0458e42a7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_66481fc0458e42a7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_66481fc0458e42a7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_66481fc0458e42a7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_66481fc0458e42a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_66481fc0458e42a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_66481fc0458e42a7)]
    fn rust_66481fc0458e42a7(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_66481fc0458e42a7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_66481fc0458e42a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_66481FC0458E42A7,
        GROUP_NAME,
        "count_rust_loop_until_cap_66481fc0458e42a7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_66481fc0458e42a7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_66481fc0458e42a7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_66481fc0458e42a7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_66481fc0458e42a7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_66481fc0458e42a7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_66481fc0458e42a7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_66481fc0458e42a7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_66481fc0458e42a7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_66481fc0458e42a7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_66481fc0458e42a7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_66481fc0458e42a7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_66481fc0458e42a7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_66481fc0458e42a7)]
    fn reference_66481fc0458e42a7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_66481fc0458e42a7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_68a1f3a61b11e801(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_68A1F3A61B11E801,
        GROUP_NAME,
        "count_rust_getwalking_68a1f3a61b11e801"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_68a1f3a61b11e801)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_68a1f3a61b11e801)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_68a1f3a61b11e801)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_68a1f3a61b11e801)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_68a1f3a61b11e801)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_68a1f3a61b11e801)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_68a1f3a61b11e801)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_68a1f3a61b11e801)]
    #[bench::space_run(args = (8usize), setup = setup_rust_68a1f3a61b11e801)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_68a1f3a61b11e801)]
    #[bench::alternating(args = (10usize), setup = setup_rust_68a1f3a61b11e801)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_68a1f3a61b11e801)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_68a1f3a61b11e801)]
    fn rust_68a1f3a61b11e801(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_68a1f3a61b11e801"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_68a1f3a61b11e801(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_68A1F3A61B11E801,
        GROUP_NAME,
        "count_rust_getwalking_68a1f3a61b11e801"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_68a1f3a61b11e801)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_68a1f3a61b11e801)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_68a1f3a61b11e801)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_68a1f3a61b11e801)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_68a1f3a61b11e801)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_68a1f3a61b11e801)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_68a1f3a61b11e801)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_68a1f3a61b11e801)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_68a1f3a61b11e801)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_68a1f3a61b11e801)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_68a1f3a61b11e801)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_68a1f3a61b11e801)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_68a1f3a61b11e801)]
    fn reference_68a1f3a61b11e801(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_68a1f3a61b11e801"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_69ef414696a97148(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_69EF414696A97148,
        GROUP_NAME,
        "count_rust_canary_workflow_sheet_append_69ef414696a97148"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_69ef414696a97148)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_69ef414696a97148)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_69ef414696a97148)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_69ef414696a97148)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_69ef414696a97148)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_69ef414696a97148)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_69ef414696a97148)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_69ef414696a97148)]
    #[bench::space_run(args = (8usize), setup = setup_rust_69ef414696a97148)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_69ef414696a97148)]
    #[bench::alternating(args = (10usize), setup = setup_rust_69ef414696a97148)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_69ef414696a97148)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_69ef414696a97148)]
    fn rust_69ef414696a97148(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_69ef414696a97148"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_69ef414696a97148(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_69EF414696A97148,
        GROUP_NAME,
        "count_rust_canary_workflow_sheet_append_69ef414696a97148"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_69ef414696a97148)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_69ef414696a97148)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_69ef414696a97148)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_69ef414696a97148)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_69ef414696a97148)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_69ef414696a97148)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_69ef414696a97148)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_69ef414696a97148)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_69ef414696a97148)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_69ef414696a97148)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_69ef414696a97148)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_69ef414696a97148)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_69ef414696a97148)]
    fn reference_69ef414696a97148(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_69ef414696a97148"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6d271369274ddd72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6D271369274DDD72,
        GROUP_NAME,
        "count_rust_getbank_6d271369274ddd72"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6d271369274ddd72)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6d271369274ddd72)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6d271369274ddd72)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6d271369274ddd72)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6d271369274ddd72)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6d271369274ddd72)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6d271369274ddd72)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6d271369274ddd72)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6d271369274ddd72)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6d271369274ddd72)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6d271369274ddd72)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6d271369274ddd72)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6d271369274ddd72)]
    fn rust_6d271369274ddd72(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6d271369274ddd72"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6d271369274ddd72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6D271369274DDD72,
        GROUP_NAME,
        "count_rust_getbank_6d271369274ddd72"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6d271369274ddd72)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6d271369274ddd72)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6d271369274ddd72)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6d271369274ddd72)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6d271369274ddd72)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6d271369274ddd72)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6d271369274ddd72)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6d271369274ddd72)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6d271369274ddd72)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6d271369274ddd72)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6d271369274ddd72)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6d271369274ddd72)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6d271369274ddd72)]
    fn reference_6d271369274ddd72(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6d271369274ddd72"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_70e9d7eab979498e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_70E9D7EAB979498E,
        GROUP_NAME,
        "count_rust_reborn_external_tool_loop_70e9d7eab979498e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_70e9d7eab979498e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_70e9d7eab979498e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_70e9d7eab979498e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_70e9d7eab979498e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_70e9d7eab979498e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_70e9d7eab979498e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_70e9d7eab979498e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_70e9d7eab979498e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_70e9d7eab979498e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_70e9d7eab979498e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_70e9d7eab979498e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_70e9d7eab979498e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_70e9d7eab979498e)]
    fn rust_70e9d7eab979498e(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_70e9d7eab979498e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_70e9d7eab979498e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_70E9D7EAB979498E,
        GROUP_NAME,
        "count_rust_reborn_external_tool_loop_70e9d7eab979498e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_70e9d7eab979498e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_70e9d7eab979498e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_70e9d7eab979498e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_70e9d7eab979498e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_70e9d7eab979498e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_70e9d7eab979498e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_70e9d7eab979498e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_70e9d7eab979498e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_70e9d7eab979498e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_70e9d7eab979498e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_70e9d7eab979498e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_70e9d7eab979498e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_70e9d7eab979498e)]
    fn reference_70e9d7eab979498e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_70e9d7eab979498e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_75ed539b95149096(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_75ED539B95149096, GROUP_NAME, "count_rust_beck_75ed539b95149096")]
    #[bench::empty(args = (0usize), setup = setup_rust_75ed539b95149096)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_75ed539b95149096)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_75ed539b95149096)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_75ed539b95149096)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_75ed539b95149096)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_75ed539b95149096)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_75ed539b95149096)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_75ed539b95149096)]
    #[bench::space_run(args = (8usize), setup = setup_rust_75ed539b95149096)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_75ed539b95149096)]
    #[bench::alternating(args = (10usize), setup = setup_rust_75ed539b95149096)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_75ed539b95149096)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_75ed539b95149096)]
    fn rust_75ed539b95149096(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_75ed539b95149096"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_75ed539b95149096(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_75ED539B95149096,
        GROUP_NAME,
        "count_rust_beck_75ed539b95149096"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_75ed539b95149096)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_75ed539b95149096)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_75ed539b95149096)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_75ed539b95149096)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_75ed539b95149096)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_75ed539b95149096)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_75ed539b95149096)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_75ed539b95149096)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_75ed539b95149096)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_75ed539b95149096)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_75ed539b95149096)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_75ed539b95149096)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_75ed539b95149096)]
    fn reference_75ed539b95149096(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_75ed539b95149096"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_778c6576473b7691(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_778C6576473B7691,
        GROUP_NAME,
        "count_rust_canary_workflow_nl_create_778c6576473b7691"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_778c6576473b7691)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_778c6576473b7691)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_778c6576473b7691)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_778c6576473b7691)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_778c6576473b7691)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_778c6576473b7691)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_778c6576473b7691)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_778c6576473b7691)]
    #[bench::space_run(args = (8usize), setup = setup_rust_778c6576473b7691)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_778c6576473b7691)]
    #[bench::alternating(args = (10usize), setup = setup_rust_778c6576473b7691)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_778c6576473b7691)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_778c6576473b7691)]
    fn rust_778c6576473b7691(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_778c6576473b7691"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_778c6576473b7691(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_778C6576473B7691,
        GROUP_NAME,
        "count_rust_canary_workflow_nl_create_778c6576473b7691"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_778c6576473b7691)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_778c6576473b7691)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_778c6576473b7691)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_778c6576473b7691)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_778c6576473b7691)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_778c6576473b7691)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_778c6576473b7691)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_778c6576473b7691)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_778c6576473b7691)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_778c6576473b7691)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_778c6576473b7691)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_778c6576473b7691)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_778c6576473b7691)]
    fn reference_778c6576473b7691(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_778c6576473b7691"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_77fe7f9f535172b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_77FE7F9F535172B2,
        GROUP_NAME,
        "count_rust_tool_notion_notion_search_77fe7f9f535172b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_77fe7f9f535172b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_77fe7f9f535172b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_77fe7f9f535172b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_77fe7f9f535172b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_77fe7f9f535172b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_77fe7f9f535172b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_77fe7f9f535172b2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_77fe7f9f535172b2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_77fe7f9f535172b2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_77fe7f9f535172b2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_77fe7f9f535172b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_77fe7f9f535172b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_77fe7f9f535172b2)]
    fn rust_77fe7f9f535172b2(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_77fe7f9f535172b2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_77fe7f9f535172b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_77FE7F9F535172B2,
        GROUP_NAME,
        "count_rust_tool_notion_notion_search_77fe7f9f535172b2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_77fe7f9f535172b2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_77fe7f9f535172b2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_77fe7f9f535172b2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_77fe7f9f535172b2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_77fe7f9f535172b2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_77fe7f9f535172b2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_77fe7f9f535172b2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_77fe7f9f535172b2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_77fe7f9f535172b2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_77fe7f9f535172b2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_77fe7f9f535172b2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_77fe7f9f535172b2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_77fe7f9f535172b2)]
    fn reference_77fe7f9f535172b2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_77fe7f9f535172b2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7e44662111467d66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7E44662111467D66,
        GROUP_NAME,
        "count_rust_getinventory_7e44662111467d66"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7e44662111467d66)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7e44662111467d66)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7e44662111467d66)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7e44662111467d66)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7e44662111467d66)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7e44662111467d66)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7e44662111467d66)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7e44662111467d66)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7e44662111467d66)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7e44662111467d66)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7e44662111467d66)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7e44662111467d66)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7e44662111467d66)]
    fn rust_7e44662111467d66(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7e44662111467d66"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7e44662111467d66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7E44662111467D66,
        GROUP_NAME,
        "count_rust_getinventory_7e44662111467d66"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7e44662111467d66)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7e44662111467d66)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7e44662111467d66)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7e44662111467d66)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7e44662111467d66)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7e44662111467d66)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7e44662111467d66)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7e44662111467d66)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7e44662111467d66)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7e44662111467d66)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7e44662111467d66)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7e44662111467d66)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7e44662111467d66)]
    fn reference_7e44662111467d66(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7e44662111467d66"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_87c5736282b31dab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_87C5736282B31DAB,
        GROUP_NAME,
        "count_rust_list_owner_routines_87c5736282b31dab"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_87c5736282b31dab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_87c5736282b31dab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_87c5736282b31dab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_87c5736282b31dab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_87c5736282b31dab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_87c5736282b31dab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_87c5736282b31dab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_87c5736282b31dab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_87c5736282b31dab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_87c5736282b31dab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_87c5736282b31dab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_87c5736282b31dab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_87c5736282b31dab)]
    fn rust_87c5736282b31dab(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_87c5736282b31dab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_87c5736282b31dab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_87C5736282B31DAB,
        GROUP_NAME,
        "count_rust_list_owner_routines_87c5736282b31dab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_87c5736282b31dab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_87c5736282b31dab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_87c5736282b31dab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_87c5736282b31dab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_87c5736282b31dab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_87c5736282b31dab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_87c5736282b31dab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_87c5736282b31dab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_87c5736282b31dab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_87c5736282b31dab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_87c5736282b31dab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_87c5736282b31dab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_87c5736282b31dab)]
    fn reference_87c5736282b31dab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_87c5736282b31dab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_963d29b72d802735(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_963D29B72D802735,
        GROUP_NAME,
        "count_rust_reborn_install_github_for_963d29b72d802735"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_963d29b72d802735)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_963d29b72d802735)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_963d29b72d802735)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_963d29b72d802735)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_963d29b72d802735)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_963d29b72d802735)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_963d29b72d802735)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_963d29b72d802735)]
    #[bench::space_run(args = (8usize), setup = setup_rust_963d29b72d802735)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_963d29b72d802735)]
    #[bench::alternating(args = (10usize), setup = setup_rust_963d29b72d802735)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_963d29b72d802735)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_963d29b72d802735)]
    fn rust_963d29b72d802735(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_963d29b72d802735"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_963d29b72d802735(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_963D29B72D802735,
        GROUP_NAME,
        "count_rust_reborn_install_github_for_963d29b72d802735"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_963d29b72d802735)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_963d29b72d802735)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_963d29b72d802735)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_963d29b72d802735)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_963d29b72d802735)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_963d29b72d802735)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_963d29b72d802735)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_963d29b72d802735)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_963d29b72d802735)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_963d29b72d802735)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_963d29b72d802735)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_963d29b72d802735)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_963d29b72d802735)]
    fn reference_963d29b72d802735(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_963d29b72d802735"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9708c8ba8f30c11d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9708C8BA8F30C11D,
        GROUP_NAME,
        "count_rust_canary_workflow_hn_fetch_9708c8ba8f30c11d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9708c8ba8f30c11d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9708c8ba8f30c11d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9708c8ba8f30c11d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9708c8ba8f30c11d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9708c8ba8f30c11d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9708c8ba8f30c11d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9708c8ba8f30c11d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9708c8ba8f30c11d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9708c8ba8f30c11d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9708c8ba8f30c11d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9708c8ba8f30c11d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9708c8ba8f30c11d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9708c8ba8f30c11d)]
    fn rust_9708c8ba8f30c11d(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9708c8ba8f30c11d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9708c8ba8f30c11d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9708C8BA8F30C11D,
        GROUP_NAME,
        "count_rust_canary_workflow_hn_fetch_9708c8ba8f30c11d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9708c8ba8f30c11d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9708c8ba8f30c11d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9708c8ba8f30c11d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9708c8ba8f30c11d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9708c8ba8f30c11d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9708c8ba8f30c11d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9708c8ba8f30c11d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9708c8ba8f30c11d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9708c8ba8f30c11d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9708c8ba8f30c11d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9708c8ba8f30c11d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9708c8ba8f30c11d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9708c8ba8f30c11d)]
    fn reference_9708c8ba8f30c11d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9708c8ba8f30c11d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9c8fa338cea231d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9C8FA338CEA231D9,
        GROUP_NAME,
        "count_rust_empty_routine_response_9c8fa338cea231d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9c8fa338cea231d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9c8fa338cea231d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9c8fa338cea231d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9c8fa338cea231d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9c8fa338cea231d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9c8fa338cea231d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9c8fa338cea231d9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9c8fa338cea231d9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9c8fa338cea231d9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9c8fa338cea231d9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9c8fa338cea231d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9c8fa338cea231d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9c8fa338cea231d9)]
    fn rust_9c8fa338cea231d9(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9c8fa338cea231d9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9c8fa338cea231d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9C8FA338CEA231D9,
        GROUP_NAME,
        "count_rust_empty_routine_response_9c8fa338cea231d9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9c8fa338cea231d9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9c8fa338cea231d9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9c8fa338cea231d9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9c8fa338cea231d9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9c8fa338cea231d9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9c8fa338cea231d9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9c8fa338cea231d9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9c8fa338cea231d9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9c8fa338cea231d9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9c8fa338cea231d9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9c8fa338cea231d9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9c8fa338cea231d9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9c8fa338cea231d9)]
    fn reference_9c8fa338cea231d9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9c8fa338cea231d9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9d1abe63b912ebb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9D1ABE63B912EBB0,
        GROUP_NAME,
        "count_rust_issue_1780_tool_failure_9d1abe63b912ebb0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9d1abe63b912ebb0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9d1abe63b912ebb0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9d1abe63b912ebb0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9d1abe63b912ebb0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9d1abe63b912ebb0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9d1abe63b912ebb0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9d1abe63b912ebb0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9d1abe63b912ebb0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9d1abe63b912ebb0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9d1abe63b912ebb0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9d1abe63b912ebb0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9d1abe63b912ebb0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9d1abe63b912ebb0)]
    fn rust_9d1abe63b912ebb0(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9d1abe63b912ebb0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9d1abe63b912ebb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9D1ABE63B912EBB0,
        GROUP_NAME,
        "count_rust_issue_1780_tool_failure_9d1abe63b912ebb0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9d1abe63b912ebb0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9d1abe63b912ebb0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9d1abe63b912ebb0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9d1abe63b912ebb0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9d1abe63b912ebb0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9d1abe63b912ebb0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9d1abe63b912ebb0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9d1abe63b912ebb0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9d1abe63b912ebb0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9d1abe63b912ebb0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9d1abe63b912ebb0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9d1abe63b912ebb0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9d1abe63b912ebb0)]
    fn reference_9d1abe63b912ebb0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9d1abe63b912ebb0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a030dd07acba650d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A030DD07ACBA650D,
        GROUP_NAME,
        "count_rust_issue_1780_loop_forever_a030dd07acba650d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a030dd07acba650d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a030dd07acba650d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a030dd07acba650d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a030dd07acba650d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a030dd07acba650d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a030dd07acba650d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a030dd07acba650d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a030dd07acba650d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a030dd07acba650d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a030dd07acba650d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a030dd07acba650d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a030dd07acba650d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a030dd07acba650d)]
    fn rust_a030dd07acba650d(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a030dd07acba650d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a030dd07acba650d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A030DD07ACBA650D,
        GROUP_NAME,
        "count_rust_issue_1780_loop_forever_a030dd07acba650d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a030dd07acba650d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a030dd07acba650d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a030dd07acba650d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a030dd07acba650d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a030dd07acba650d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a030dd07acba650d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a030dd07acba650d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a030dd07acba650d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a030dd07acba650d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a030dd07acba650d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a030dd07acba650d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a030dd07acba650d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a030dd07acba650d)]
    fn reference_a030dd07acba650d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a030dd07acba650d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a0a5b9c76b83115f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A0A5B9C76B83115F,
        GROUP_NAME,
        "count_rust_link_test_a0a5b9c76b83115f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a0a5b9c76b83115f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a0a5b9c76b83115f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a0a5b9c76b83115f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a0a5b9c76b83115f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a0a5b9c76b83115f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a0a5b9c76b83115f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a0a5b9c76b83115f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a0a5b9c76b83115f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a0a5b9c76b83115f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a0a5b9c76b83115f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a0a5b9c76b83115f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a0a5b9c76b83115f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a0a5b9c76b83115f)]
    fn rust_a0a5b9c76b83115f(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a0a5b9c76b83115f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a0a5b9c76b83115f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A0A5B9C76B83115F,
        GROUP_NAME,
        "count_rust_link_test_a0a5b9c76b83115f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a0a5b9c76b83115f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a0a5b9c76b83115f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a0a5b9c76b83115f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a0a5b9c76b83115f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a0a5b9c76b83115f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a0a5b9c76b83115f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a0a5b9c76b83115f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a0a5b9c76b83115f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a0a5b9c76b83115f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a0a5b9c76b83115f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a0a5b9c76b83115f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a0a5b9c76b83115f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a0a5b9c76b83115f)]
    fn reference_a0a5b9c76b83115f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a0a5b9c76b83115f"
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
                criterion::BenchmarkId::new(RUST_03F42EEA72154959.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_03f42eea72154959(regime);
                    bencher.iter(|| rust_03f42eea72154959(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_03F42EEA72154959.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_03f42eea72154959(regime);
                    bencher.iter(|| reference_03f42eea72154959(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_072C000BF9041F9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_072c000bf9041f9b(regime);
                    bencher.iter(|| rust_072c000bf9041f9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_072C000BF9041F9B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_072c000bf9041f9b(regime);
                    bencher.iter(|| reference_072c000bf9041f9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0E6670FF1E34DA20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0e6670ff1e34da20(regime);
                    bencher.iter(|| rust_0e6670ff1e34da20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0E6670FF1E34DA20.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0e6670ff1e34da20(regime);
                    bencher.iter(|| reference_0e6670ff1e34da20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_18A5D9DFAF66E87E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_18a5d9dfaf66e87e(regime);
                    bencher.iter(|| rust_18a5d9dfaf66e87e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_18A5D9DFAF66E87E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_18a5d9dfaf66e87e(regime);
                    bencher.iter(|| reference_18a5d9dfaf66e87e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B527396179306A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b527396179306a4(regime);
                    bencher.iter(|| rust_1b527396179306a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B527396179306A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b527396179306a4(regime);
                    bencher.iter(|| reference_1b527396179306a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1C9C0654BD5FC25E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1c9c0654bd5fc25e(regime);
                    bencher.iter(|| rust_1c9c0654bd5fc25e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1C9C0654BD5FC25E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1c9c0654bd5fc25e(regime);
                    bencher.iter(|| reference_1c9c0654bd5fc25e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_25F3EBEDD4BEDE81.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_25f3ebedd4bede81(regime);
                    bencher.iter(|| rust_25f3ebedd4bede81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_25F3EBEDD4BEDE81.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_25f3ebedd4bede81(regime);
                    bencher.iter(|| reference_25f3ebedd4bede81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_28035CCBF4A1C209.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_28035ccbf4a1c209(regime);
                    bencher.iter(|| rust_28035ccbf4a1c209(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_28035CCBF4A1C209.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_28035ccbf4a1c209(regime);
                    bencher.iter(|| reference_28035ccbf4a1c209(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2D5173F1A4C91C8B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2d5173f1a4c91c8b(regime);
                    bencher.iter(|| rust_2d5173f1a4c91c8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2D5173F1A4C91C8B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2d5173f1a4c91c8b(regime);
                    bencher.iter(|| reference_2d5173f1a4c91c8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_310C111F11EC1CF4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_310c111f11ec1cf4(regime);
                    bencher.iter(|| rust_310c111f11ec1cf4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_310C111F11EC1CF4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_310c111f11ec1cf4(regime);
                    bencher.iter(|| reference_310c111f11ec1cf4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3E58AA00465F5442.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3e58aa00465f5442(regime);
                    bencher.iter(|| rust_3e58aa00465f5442(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3E58AA00465F5442.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3e58aa00465f5442(regime);
                    bencher.iter(|| reference_3e58aa00465f5442(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_40DA1C3001B50BDB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_40da1c3001b50bdb(regime);
                    bencher.iter(|| rust_40da1c3001b50bdb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_40DA1C3001B50BDB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_40da1c3001b50bdb(regime);
                    bencher.iter(|| reference_40da1c3001b50bdb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_459DB87AB49112E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_459db87ab49112e2(regime);
                    bencher.iter(|| rust_459db87ab49112e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_459DB87AB49112E2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_459db87ab49112e2(regime);
                    bencher.iter(|| reference_459db87ab49112e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5893B2976D2C4329.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5893b2976d2c4329(regime);
                    bencher.iter(|| rust_5893b2976d2c4329(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5893B2976D2C4329.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5893b2976d2c4329(regime);
                    bencher.iter(|| reference_5893b2976d2c4329(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5AC137FA439D8E14.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5ac137fa439d8e14(regime);
                    bencher.iter(|| rust_5ac137fa439d8e14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5AC137FA439D8E14.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5ac137fa439d8e14(regime);
                    bencher.iter(|| reference_5ac137fa439d8e14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5F37B9144AA42A1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5f37b9144aa42a1f(regime);
                    bencher.iter(|| rust_5f37b9144aa42a1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5F37B9144AA42A1F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5f37b9144aa42a1f(regime);
                    bencher.iter(|| reference_5f37b9144aa42a1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_66481FC0458E42A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_66481fc0458e42a7(regime);
                    bencher.iter(|| rust_66481fc0458e42a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_66481FC0458E42A7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_66481fc0458e42a7(regime);
                    bencher.iter(|| reference_66481fc0458e42a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_68A1F3A61B11E801.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_68a1f3a61b11e801(regime);
                    bencher.iter(|| rust_68a1f3a61b11e801(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_68A1F3A61B11E801.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_68a1f3a61b11e801(regime);
                    bencher.iter(|| reference_68a1f3a61b11e801(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_69EF414696A97148.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_69ef414696a97148(regime);
                    bencher.iter(|| rust_69ef414696a97148(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_69EF414696A97148.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_69ef414696a97148(regime);
                    bencher.iter(|| reference_69ef414696a97148(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6D271369274DDD72.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6d271369274ddd72(regime);
                    bencher.iter(|| rust_6d271369274ddd72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6D271369274DDD72.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6d271369274ddd72(regime);
                    bencher.iter(|| reference_6d271369274ddd72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_70E9D7EAB979498E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_70e9d7eab979498e(regime);
                    bencher.iter(|| rust_70e9d7eab979498e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_70E9D7EAB979498E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_70e9d7eab979498e(regime);
                    bencher.iter(|| reference_70e9d7eab979498e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_75ED539B95149096.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_75ed539b95149096(regime);
                    bencher.iter(|| rust_75ed539b95149096(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_75ED539B95149096.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_75ed539b95149096(regime);
                    bencher.iter(|| reference_75ed539b95149096(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_778C6576473B7691.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_778c6576473b7691(regime);
                    bencher.iter(|| rust_778c6576473b7691(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_778C6576473B7691.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_778c6576473b7691(regime);
                    bencher.iter(|| reference_778c6576473b7691(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_77FE7F9F535172B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_77fe7f9f535172b2(regime);
                    bencher.iter(|| rust_77fe7f9f535172b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_77FE7F9F535172B2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_77fe7f9f535172b2(regime);
                    bencher.iter(|| reference_77fe7f9f535172b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7E44662111467D66.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7e44662111467d66(regime);
                    bencher.iter(|| rust_7e44662111467d66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7E44662111467D66.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7e44662111467d66(regime);
                    bencher.iter(|| reference_7e44662111467d66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_87C5736282B31DAB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_87c5736282b31dab(regime);
                    bencher.iter(|| rust_87c5736282b31dab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_87C5736282B31DAB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_87c5736282b31dab(regime);
                    bencher.iter(|| reference_87c5736282b31dab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_963D29B72D802735.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_963d29b72d802735(regime);
                    bencher.iter(|| rust_963d29b72d802735(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_963D29B72D802735.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_963d29b72d802735(regime);
                    bencher.iter(|| reference_963d29b72d802735(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9708C8BA8F30C11D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9708c8ba8f30c11d(regime);
                    bencher.iter(|| rust_9708c8ba8f30c11d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9708C8BA8F30C11D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9708c8ba8f30c11d(regime);
                    bencher.iter(|| reference_9708c8ba8f30c11d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9C8FA338CEA231D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9c8fa338cea231d9(regime);
                    bencher.iter(|| rust_9c8fa338cea231d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9C8FA338CEA231D9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9c8fa338cea231d9(regime);
                    bencher.iter(|| reference_9c8fa338cea231d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9D1ABE63B912EBB0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9d1abe63b912ebb0(regime);
                    bencher.iter(|| rust_9d1abe63b912ebb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9D1ABE63B912EBB0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9d1abe63b912ebb0(regime);
                    bencher.iter(|| reference_9d1abe63b912ebb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A030DD07ACBA650D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a030dd07acba650d(regime);
                    bencher.iter(|| rust_a030dd07acba650d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A030DD07ACBA650D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a030dd07acba650d(regime);
                    bencher.iter(|| reference_a030dd07acba650d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A0A5B9C76B83115F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a0a5b9c76b83115f(regime);
                    bencher.iter(|| rust_a0a5b9c76b83115f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A0A5B9C76B83115F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a0a5b9c76b83115f(regime);
                    bencher.iter(|| reference_a0a5b9c76b83115f(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_03F42EEA72154959 , REFERENCE_03F42EEA72154959 , RUST_072C000BF9041F9B , REFERENCE_072C000BF9041F9B , RUST_0E6670FF1E34DA20 , REFERENCE_0E6670FF1E34DA20 , RUST_18A5D9DFAF66E87E , REFERENCE_18A5D9DFAF66E87E , RUST_1B527396179306A4 , REFERENCE_1B527396179306A4 , RUST_1C9C0654BD5FC25E , REFERENCE_1C9C0654BD5FC25E , RUST_25F3EBEDD4BEDE81 , REFERENCE_25F3EBEDD4BEDE81 , RUST_28035CCBF4A1C209 , REFERENCE_28035CCBF4A1C209 , RUST_2D5173F1A4C91C8B , REFERENCE_2D5173F1A4C91C8B , RUST_310C111F11EC1CF4 , REFERENCE_310C111F11EC1CF4 , RUST_3E58AA00465F5442 , REFERENCE_3E58AA00465F5442 , RUST_40DA1C3001B50BDB , REFERENCE_40DA1C3001B50BDB , RUST_459DB87AB49112E2 , REFERENCE_459DB87AB49112E2 , RUST_5893B2976D2C4329 , REFERENCE_5893B2976D2C4329 , RUST_5AC137FA439D8E14 , REFERENCE_5AC137FA439D8E14 , RUST_5F37B9144AA42A1F , REFERENCE_5F37B9144AA42A1F , RUST_66481FC0458E42A7 , REFERENCE_66481FC0458E42A7 , RUST_68A1F3A61B11E801 , REFERENCE_68A1F3A61B11E801 , RUST_69EF414696A97148 , REFERENCE_69EF414696A97148 , RUST_6D271369274DDD72 , REFERENCE_6D271369274DDD72 , RUST_70E9D7EAB979498E , REFERENCE_70E9D7EAB979498E , RUST_75ED539B95149096 , REFERENCE_75ED539B95149096 , RUST_778C6576473B7691 , REFERENCE_778C6576473B7691 , RUST_77FE7F9F535172B2 , REFERENCE_77FE7F9F535172B2 , RUST_7E44662111467D66 , REFERENCE_7E44662111467D66 , RUST_87C5736282B31DAB , REFERENCE_87C5736282B31DAB , RUST_963D29B72D802735 , REFERENCE_963D29B72D802735 , RUST_9708C8BA8F30C11D , REFERENCE_9708C8BA8F30C11D , RUST_9C8FA338CEA231D9 , REFERENCE_9C8FA338CEA231D9 , RUST_9D1ABE63B912EBB0 , REFERENCE_9D1ABE63B912EBB0 , RUST_A030DD07ACBA650D , REFERENCE_A030DD07ACBA650D , RUST_A0A5B9C76B83115F , REFERENCE_A0A5B9C76B83115F] , } , } ,);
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
