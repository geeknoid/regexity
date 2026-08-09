//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_alternation_ascii_001";
regexity::regex!(
    Native0,
    "--((no-|)(wrap-functions|lower|freethreading-compatible|latex-doc)|debug-capi|quiet|skip-empty-wrappers)|-include",
    dialect = Python
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "--((no-|)(wrap-functions|lower|freethreading-compatible|latex-doc)|debug-capi|quiet|skip-empty-wrappers)|-include",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "\\$\\\\[a-zA-Z]+|\\\\[a-zA-Z]+\\$",
    dialect = Python
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\$\\\\[a-zA-Z]+|\\\\[a-zA-Z]+\\$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "// *no-check-names|#error", dialect = Python);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "// *no-check-names|#error", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "[a-z0-9]|[a-z0-9][a-z0-9._-]*[a-z0-9]",
    dialect = Python
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "[a-z0-9]|[a-z0-9][a-z0-9._-]*[a-z0-9]",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "[;&|><`$()]|\\r|\\n", dialect = Python);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "[;&|><`$()]|\\r|\\n", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "/|(?:[ \\t]*;[ \\t]*)", dialect = Python);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "/|(?:[ \\t]*;[ \\t]*)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\n|\\r\\n?", dialect = Python);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\n|\\r\\n?", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "(?:LL\\.M\\.|M\\.(?:A|Sc|Ed|Eng|Res|Phil|B\\.A|F\\.A|L\\.M)\\.|M[A-Z][A-Za-z.]*)",
    dialect = Python
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "(?:LL\\.M\\.|M\\.(?:A|Sc|Ed|Eng|Res|Phil|B\\.A|F\\.A|L\\.M)\\.|M[A-Z][A-Za-z.]*)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "check mock mcp|mock mcp search", dialect = Python);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "check mock mcp|mock mcp search", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "list next calendar event|check calendar next event",
    dialect = Python
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "list next calendar event|check calendar next event",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "what time|current time", dialect = Python);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "what time|current time", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "check gmail unread|gmail unread",
    dialect = Python
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "check gmail unread|gmail unread", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "fetch latest news|latest news", dialect = Python);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "fetch latest news|latest news", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "Tool `mock_mcp_mock_search` returned:|The mock_mcp_mock_search tool returned:",
    dialect = Python
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "Tool `mock_mcp_mock_search` returned:|The mock_mcp_mock_search tool returned:",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "%\\(batch_time\\)s|%\\(batch_id\\)",
    dialect = Python
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "%\\(batch_time\\)s|%\\(batch_id\\)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "You said you would perform an action|You expressed intent",
    dialect = Python
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "You said you would perform an action|You expressed intent",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "skill|install", dialect = Python);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "skill|install", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "Tool `gmail` returned:|The gmail tool returned:",
    dialect = Python
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "Tool `gmail` returned:|The gmail tool returned:",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\r\\n|\\r|\\n", dialect = Python);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\r\\n|\\r|\\n", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "refresh-mid-response|slow response|slowly",
    dialect = Python
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "refresh-mid-response|slow response|slowly",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "\n        ->\\*    |    \\.\\*    |    \\,\n    |   (<<|>>)=?    |    &&    |    \\|\\|\n    |   !=\n    |   [<>=/*%+|&^~-]=?\n    ",
    dialect = Python
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "\n        ->\\*    |    \\.\\*    |    \\,\n    |   (<<|>>)=?    |    &&    |    \\|\\|\n    |   !=\n    |   [<>=/*%+|&^~-]=?\n    ",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "the level|this level|the map|throughout|across the level|there (?:is|are) (?:essentially )?no|the (?:entire|whole)|no alternate route|cannot meaningfully|principal|overall",
    dialect = Python
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "the level|this level|the map|throughout|across the level|there (?:is|are) (?:essentially )?no|the (?:entire|whole)|no alternate route|cannot meaningfully|principal|overall",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "\\{\\{|\\}\\}|\\{%|%\\}|\\{#|#\\}",
    dialect = Python
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\{\\{|\\}\\}|\\{%|%\\}|\\{#|#\\}", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "api|token|key|secret|password|signature",
    dialect = Python
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "api|token|key|secret|password|signature",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "API|TOKEN|KEY|SECRET|PASS|PROFANITIES_LIST|SIGNATURE|DATABASE|BEAT_DBURI",
    dialect = Python
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "API|TOKEN|KEY|SECRET|PASS|PROFANITIES_LIST|SIGNATURE|DATABASE|BEAT_DBURI",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
static ENTRIES: [support::Entry; 25usize] = [
    support::Entry {
        local: 0usize,
        index: 3322usize,
        id: "810823a52d12abed",
        pattern: "--((no-|)(wrap-functions|lower|freethreading-compatible|latex-doc)|debug-capi|quiet|skip-empty-wrappers)|-include",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/f2py2e.py#L629",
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
        index: 15064usize,
        id: "f745ad4d0213e9f7",
        pattern: "\\$\\\\[a-zA-Z]+|\\\\[a-zA-Z]+\\$",
        engine: "Python re",
        url: "https://github.com/harvard-edge/cs249r_book/blob/2b2b91b900f44476835c24183938dc0f0c617b9e/tools/audit/audit_math_pdf.py#L54",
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
        index: 15268usize,
        id: "91db5242326f2e5f",
        pattern: "// *no-check-names|#error",
        engine: "Python re",
        url: "https://github.com/ruuvi/ruuvi.gateway_esp.c/blob/3530e6e650a07c6bec5a7a6a9974fcd279f5cd96/components/mbedtls/mbedtls/tests/scripts/check_names.py#L427",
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
        index: 6142usize,
        id: "29c9ce539b9772e5",
        pattern: "[a-z0-9]|[a-z0-9][a-z0-9._-]*[a-z0-9]",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/packaging/utils.py#L71",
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
        index: 15170usize,
        id: "867b4a7881eeccff",
        pattern: "[;&|><`$()]|\\r|\\n",
        engine: "Python re",
        url: "https://github.com/xhr-labs/agent-xhr-plugins/blob/ef9bd873ed34f3a20694234626c9ddbbd9a3a1ac/plugins/xhr-assistant-linux-x64/lib/xhr_assistant_mcp/runtime.py#L18",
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
        index: 3679usize,
        id: "3b65f60f0f2b596b",
        pattern: "/|(?:[ \\t]*;[ \\t]*)",
        engine: "Python re",
        url: "https://github.com/pallets/werkzeug/blob/0005c79e09bae5f4cc2bd8ccd468d7dafe24a455/src/werkzeug/datastructures/accept.py#L247",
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
        index: 8106usize,
        id: "6efb4d413dce86c6",
        pattern: "\\n|\\r\\n?",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/email/policy.py#L30",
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
        index: 15131usize,
        id: "f3282b3972fa9da2",
        pattern: "(?:LL\\.M\\.|M\\.(?:A|Sc|Ed|Eng|Res|Phil|B\\.A|F\\.A|L\\.M)\\.|M[A-Z][A-Za-z.]*)",
        engine: "Python re",
        url: "https://github.com/lione12138/gradwindow/blob/fba07cc2e515f84b02349d8a7bd650f3d4cdc0b5/src/gradwindow/programme_adapters/wurzburg.py#L15",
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
        index: 15243usize,
        id: "343ba1e6ac3b76fd",
        pattern: "check mock mcp|mock mcp search",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L652",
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
        index: 15244usize,
        id: "5eb1198739e30c0b",
        pattern: "list next calendar event|check calendar next event",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L657",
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
        index: 15247usize,
        id: "69b014c3500c1c8e",
        pattern: "what time|current time",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L683",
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
        index: 15241usize,
        id: "6c0a0d9bfb426771",
        pattern: "check gmail unread|gmail unread",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L635",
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
        index: 15242usize,
        id: "7b421edbfaa49aab",
        pattern: "fetch latest news|latest news",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L644",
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
        index: 15209usize,
        id: "93a1f2f99646d124",
        pattern: "Tool `mock_mcp_mock_search` returned:|The mock_mcp_mock_search tool returned:",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L74",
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
        index: 409usize,
        id: "b253a4b9fb9df07c",
        pattern: "%\\(batch_time\\)s|%\\(batch_id\\)",
        engine: "Python re",
        url: "https://github.com/scrapy/scrapy/blob/eb778e639bef8a497264201f41bc61d014296820/scrapy/extensions/feedexport.py#L724",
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
        index: 15198usize,
        id: "b488e0711fe2c2a7",
        pattern: "You said you would perform an action|You expressed intent",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L1612",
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
        index: 15216usize,
        id: "cae365a19ed38b45",
        pattern: "skill|install",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L103",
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
        index: 15210usize,
        id: "dfbab27aca9945f8",
        pattern: "Tool `gmail` returned:|The gmail tool returned:",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L81",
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
        index: 8146usize,
        id: "8fbfc9a01dcca685",
        pattern: "\\r\\n|\\r|\\n",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/email/feedparser.py#L31",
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
        index: 15265usize,
        id: "9204bbbafb788611",
        pattern: "refresh-mid-response|slow response|slowly",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L1414",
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
        index: 30usize,
        id: "615ea4a809cec8aa",
        pattern: "\n        ->\\*    |    \\.\\*    |    \\,\n    |   (<<|>>)=?    |    &&    |    \\|\\|\n    |   !=\n    |   [<>=/*%+|&^~-]=?\n    ",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/domains/cpp/_ids.py#L282",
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
        index: 15289usize,
        id: "54716fb6ec0aecdd",
        pattern: "the level|this level|the map|throughout|across the level|there (?:is|are) (?:essentially )?no|the (?:entire|whole)|no alternate route|cannot meaningfully|principal|overall",
        engine: "Python re",
        url: "https://github.com/SegfaultEvan/goldeneye-native/blob/1b79448a1a3e28c77e56501c2c5054b8a01a9dc7/tools/audit_constraints_vs_geometry.py#L64",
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
        index: 15330usize,
        id: "7cb03ddcb291908b",
        pattern: "\\{\\{|\\}\\}|\\{%|%\\}|\\{#|#\\}",
        engine: "Python re",
        url: "https://github.com/Agenticstiger/forge-cli/blob/21af04556ad9a06dae2f7d44f92b7e90edc83929/fluid_build/cli/import_workflow/dbt.py#L1180",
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
        index: 13067usize,
        id: "950e108d2f578b16",
        pattern: "api|token|key|secret|password|signature",
        engine: "Python re",
        url: "https://github.com/django/django/blob/0b40210e4808937a7c0922e8b7502bff4752faa3/django/contrib/auth/__init__.py#L84",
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
        index: 4591usize,
        id: "488b1769d0ecc2db",
        pattern: "API|TOKEN|KEY|SECRET|PASS|PROFANITIES_LIST|SIGNATURE|DATABASE|BEAT_DBURI",
        engine: "Python re",
        url: "https://github.com/celery/celery/blob/8d2bccca0478cad48f31a75eaebc0ce389f65425/celery/app/utils.py#L37",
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
];
mod measurements {
    use super::*;
    fn setup_native_810823a52d12abed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_810823A52D12ABED,
        GROUP_NAME,
        "count_python_no_wrap_functions_lower_810823a52d12abed"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_810823a52d12abed)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_810823a52d12abed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_810823a52d12abed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_810823a52d12abed)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_810823a52d12abed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_810823a52d12abed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_810823a52d12abed)]
    #[bench::zero_run(args = (7usize), setup = setup_native_810823a52d12abed)]
    #[bench::space_run(args = (8usize), setup = setup_native_810823a52d12abed)]
    #[bench::newline_run(args = (9usize), setup = setup_native_810823a52d12abed)]
    #[bench::alternating(args = (10usize), setup = setup_native_810823a52d12abed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_810823a52d12abed)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_810823a52d12abed)]
    fn native_810823a52d12abed(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_810823a52d12abed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_810823a52d12abed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_810823A52D12ABED,
        GROUP_NAME,
        "count_rust_no_wrap_functions_lower_810823a52d12abed"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_810823a52d12abed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_810823a52d12abed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_810823a52d12abed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_810823a52d12abed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_810823a52d12abed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_810823a52d12abed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_810823a52d12abed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_810823a52d12abed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_810823a52d12abed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_810823a52d12abed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_810823a52d12abed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_810823a52d12abed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_810823a52d12abed)]
    fn rust_810823a52d12abed(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_810823a52d12abed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_810823a52d12abed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_810823A52D12ABED,
        GROUP_NAME,
        "count_rust_no_wrap_functions_lower_810823a52d12abed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_810823a52d12abed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_810823a52d12abed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_810823a52d12abed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_810823a52d12abed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_810823a52d12abed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_810823a52d12abed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_810823a52d12abed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_810823a52d12abed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_810823a52d12abed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_810823a52d12abed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_810823a52d12abed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_810823a52d12abed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_810823a52d12abed)]
    fn reference_810823a52d12abed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_810823a52d12abed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f745ad4d0213e9f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F745AD4D0213E9F7,
        GROUP_NAME,
        "count_rust_a_za_z_a_f745ad4d0213e9f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f745ad4d0213e9f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f745ad4d0213e9f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f745ad4d0213e9f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f745ad4d0213e9f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f745ad4d0213e9f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f745ad4d0213e9f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f745ad4d0213e9f7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f745ad4d0213e9f7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f745ad4d0213e9f7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f745ad4d0213e9f7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f745ad4d0213e9f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f745ad4d0213e9f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f745ad4d0213e9f7)]
    fn rust_f745ad4d0213e9f7(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f745ad4d0213e9f7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f745ad4d0213e9f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F745AD4D0213E9F7,
        GROUP_NAME,
        "count_rust_a_za_z_a_f745ad4d0213e9f7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f745ad4d0213e9f7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f745ad4d0213e9f7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f745ad4d0213e9f7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f745ad4d0213e9f7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f745ad4d0213e9f7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f745ad4d0213e9f7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f745ad4d0213e9f7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f745ad4d0213e9f7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f745ad4d0213e9f7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f745ad4d0213e9f7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f745ad4d0213e9f7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f745ad4d0213e9f7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f745ad4d0213e9f7)]
    fn reference_f745ad4d0213e9f7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f745ad4d0213e9f7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_91db5242326f2e5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_91DB5242326F2E5F,
        GROUP_NAME,
        "count_rust_no_check_names_error_91db5242326f2e5f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_91db5242326f2e5f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_91db5242326f2e5f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_91db5242326f2e5f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_91db5242326f2e5f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_91db5242326f2e5f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_91db5242326f2e5f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_91db5242326f2e5f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_91db5242326f2e5f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_91db5242326f2e5f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_91db5242326f2e5f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_91db5242326f2e5f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_91db5242326f2e5f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_91db5242326f2e5f)]
    fn rust_91db5242326f2e5f(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_91db5242326f2e5f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_91db5242326f2e5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_91DB5242326F2E5F,
        GROUP_NAME,
        "count_rust_no_check_names_error_91db5242326f2e5f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_91db5242326f2e5f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_91db5242326f2e5f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_91db5242326f2e5f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_91db5242326f2e5f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_91db5242326f2e5f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_91db5242326f2e5f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_91db5242326f2e5f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_91db5242326f2e5f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_91db5242326f2e5f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_91db5242326f2e5f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_91db5242326f2e5f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_91db5242326f2e5f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_91db5242326f2e5f)]
    fn reference_91db5242326f2e5f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_91db5242326f2e5f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_29c9ce539b9772e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_29C9CE539B9772E5,
        GROUP_NAME,
        "count_rust_a_z0_9_a_29c9ce539b9772e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_29c9ce539b9772e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_29c9ce539b9772e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_29c9ce539b9772e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_29c9ce539b9772e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_29c9ce539b9772e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_29c9ce539b9772e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_29c9ce539b9772e5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_29c9ce539b9772e5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_29c9ce539b9772e5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_29c9ce539b9772e5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_29c9ce539b9772e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_29c9ce539b9772e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_29c9ce539b9772e5)]
    fn rust_29c9ce539b9772e5(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_29c9ce539b9772e5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_29c9ce539b9772e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_29C9CE539B9772E5,
        GROUP_NAME,
        "count_rust_a_z0_9_a_29c9ce539b9772e5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_29c9ce539b9772e5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_29c9ce539b9772e5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_29c9ce539b9772e5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_29c9ce539b9772e5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_29c9ce539b9772e5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_29c9ce539b9772e5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_29c9ce539b9772e5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_29c9ce539b9772e5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_29c9ce539b9772e5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_29c9ce539b9772e5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_29c9ce539b9772e5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_29c9ce539b9772e5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_29c9ce539b9772e5)]
    fn reference_29c9ce539b9772e5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_29c9ce539b9772e5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_867b4a7881eeccff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_867B4A7881EECCFF, GROUP_NAME, "count_rust_r_n_867b4a7881eeccff")]
    #[bench::empty(args = (0usize), setup = setup_rust_867b4a7881eeccff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_867b4a7881eeccff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_867b4a7881eeccff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_867b4a7881eeccff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_867b4a7881eeccff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_867b4a7881eeccff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_867b4a7881eeccff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_867b4a7881eeccff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_867b4a7881eeccff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_867b4a7881eeccff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_867b4a7881eeccff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_867b4a7881eeccff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_867b4a7881eeccff)]
    fn rust_867b4a7881eeccff(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_867b4a7881eeccff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_867b4a7881eeccff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_867B4A7881EECCFF,
        GROUP_NAME,
        "count_rust_r_n_867b4a7881eeccff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_867b4a7881eeccff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_867b4a7881eeccff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_867b4a7881eeccff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_867b4a7881eeccff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_867b4a7881eeccff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_867b4a7881eeccff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_867b4a7881eeccff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_867b4a7881eeccff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_867b4a7881eeccff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_867b4a7881eeccff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_867b4a7881eeccff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_867b4a7881eeccff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_867b4a7881eeccff)]
    fn reference_867b4a7881eeccff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_867b4a7881eeccff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3b65f60f0f2b596b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3B65F60F0F2B596B, GROUP_NAME, "count_rust_t_t_3b65f60f0f2b596b")]
    #[bench::empty(args = (0usize), setup = setup_rust_3b65f60f0f2b596b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3b65f60f0f2b596b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3b65f60f0f2b596b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3b65f60f0f2b596b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3b65f60f0f2b596b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3b65f60f0f2b596b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3b65f60f0f2b596b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3b65f60f0f2b596b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3b65f60f0f2b596b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3b65f60f0f2b596b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3b65f60f0f2b596b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3b65f60f0f2b596b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3b65f60f0f2b596b)]
    fn rust_3b65f60f0f2b596b(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3b65f60f0f2b596b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3b65f60f0f2b596b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3B65F60F0F2B596B,
        GROUP_NAME,
        "count_rust_t_t_3b65f60f0f2b596b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3b65f60f0f2b596b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3b65f60f0f2b596b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3b65f60f0f2b596b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3b65f60f0f2b596b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3b65f60f0f2b596b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3b65f60f0f2b596b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3b65f60f0f2b596b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3b65f60f0f2b596b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3b65f60f0f2b596b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3b65f60f0f2b596b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3b65f60f0f2b596b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3b65f60f0f2b596b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3b65f60f0f2b596b)]
    fn reference_3b65f60f0f2b596b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3b65f60f0f2b596b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6efb4d413dce86c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6EFB4D413DCE86C6, GROUP_NAME, "count_rust_n_r_n_6efb4d413dce86c6")]
    #[bench::empty(args = (0usize), setup = setup_rust_6efb4d413dce86c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6efb4d413dce86c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6efb4d413dce86c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6efb4d413dce86c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6efb4d413dce86c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6efb4d413dce86c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6efb4d413dce86c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6efb4d413dce86c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6efb4d413dce86c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6efb4d413dce86c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6efb4d413dce86c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6efb4d413dce86c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6efb4d413dce86c6)]
    fn rust_6efb4d413dce86c6(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6efb4d413dce86c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6efb4d413dce86c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6EFB4D413DCE86C6,
        GROUP_NAME,
        "count_rust_n_r_n_6efb4d413dce86c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6efb4d413dce86c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6efb4d413dce86c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6efb4d413dce86c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6efb4d413dce86c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6efb4d413dce86c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6efb4d413dce86c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6efb4d413dce86c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6efb4d413dce86c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6efb4d413dce86c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6efb4d413dce86c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6efb4d413dce86c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6efb4d413dce86c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6efb4d413dce86c6)]
    fn reference_6efb4d413dce86c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6efb4d413dce86c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f3282b3972fa9da2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F3282B3972FA9DA2,
        GROUP_NAME,
        "count_rust_ll_m_m_a_f3282b3972fa9da2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f3282b3972fa9da2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f3282b3972fa9da2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f3282b3972fa9da2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f3282b3972fa9da2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f3282b3972fa9da2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f3282b3972fa9da2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f3282b3972fa9da2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f3282b3972fa9da2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f3282b3972fa9da2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f3282b3972fa9da2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f3282b3972fa9da2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f3282b3972fa9da2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f3282b3972fa9da2)]
    fn rust_f3282b3972fa9da2(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f3282b3972fa9da2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f3282b3972fa9da2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F3282B3972FA9DA2,
        GROUP_NAME,
        "count_rust_ll_m_m_a_f3282b3972fa9da2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f3282b3972fa9da2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f3282b3972fa9da2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f3282b3972fa9da2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f3282b3972fa9da2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f3282b3972fa9da2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f3282b3972fa9da2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f3282b3972fa9da2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f3282b3972fa9da2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f3282b3972fa9da2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f3282b3972fa9da2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f3282b3972fa9da2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f3282b3972fa9da2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f3282b3972fa9da2)]
    fn reference_f3282b3972fa9da2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f3282b3972fa9da2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_343ba1e6ac3b76fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_343BA1E6AC3B76FD,
        GROUP_NAME,
        "count_rust_check_mock_mcp_mock_343ba1e6ac3b76fd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_343ba1e6ac3b76fd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_343ba1e6ac3b76fd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_343ba1e6ac3b76fd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_343ba1e6ac3b76fd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_343ba1e6ac3b76fd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_343ba1e6ac3b76fd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_343ba1e6ac3b76fd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_343ba1e6ac3b76fd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_343ba1e6ac3b76fd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_343ba1e6ac3b76fd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_343ba1e6ac3b76fd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_343ba1e6ac3b76fd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_343ba1e6ac3b76fd)]
    fn rust_343ba1e6ac3b76fd(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_343ba1e6ac3b76fd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_343ba1e6ac3b76fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_343BA1E6AC3B76FD,
        GROUP_NAME,
        "count_rust_check_mock_mcp_mock_343ba1e6ac3b76fd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_343ba1e6ac3b76fd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_343ba1e6ac3b76fd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_343ba1e6ac3b76fd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_343ba1e6ac3b76fd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_343ba1e6ac3b76fd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_343ba1e6ac3b76fd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_343ba1e6ac3b76fd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_343ba1e6ac3b76fd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_343ba1e6ac3b76fd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_343ba1e6ac3b76fd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_343ba1e6ac3b76fd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_343ba1e6ac3b76fd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_343ba1e6ac3b76fd)]
    fn reference_343ba1e6ac3b76fd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_343ba1e6ac3b76fd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5eb1198739e30c0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5EB1198739E30C0B,
        GROUP_NAME,
        "count_rust_list_next_calendar_event_5eb1198739e30c0b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5eb1198739e30c0b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5eb1198739e30c0b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5eb1198739e30c0b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5eb1198739e30c0b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5eb1198739e30c0b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5eb1198739e30c0b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5eb1198739e30c0b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5eb1198739e30c0b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5eb1198739e30c0b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5eb1198739e30c0b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5eb1198739e30c0b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5eb1198739e30c0b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5eb1198739e30c0b)]
    fn rust_5eb1198739e30c0b(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5eb1198739e30c0b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5eb1198739e30c0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5EB1198739E30C0B,
        GROUP_NAME,
        "count_rust_list_next_calendar_event_5eb1198739e30c0b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5eb1198739e30c0b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5eb1198739e30c0b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5eb1198739e30c0b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5eb1198739e30c0b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5eb1198739e30c0b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5eb1198739e30c0b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5eb1198739e30c0b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5eb1198739e30c0b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5eb1198739e30c0b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5eb1198739e30c0b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5eb1198739e30c0b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5eb1198739e30c0b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5eb1198739e30c0b)]
    fn reference_5eb1198739e30c0b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5eb1198739e30c0b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_69b014c3500c1c8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_69B014C3500C1C8E,
        GROUP_NAME,
        "count_rust_what_time_current_time_69b014c3500c1c8e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_69b014c3500c1c8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_69b014c3500c1c8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_69b014c3500c1c8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_69b014c3500c1c8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_69b014c3500c1c8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_69b014c3500c1c8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_69b014c3500c1c8e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_69b014c3500c1c8e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_69b014c3500c1c8e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_69b014c3500c1c8e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_69b014c3500c1c8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_69b014c3500c1c8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_69b014c3500c1c8e)]
    fn rust_69b014c3500c1c8e(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_69b014c3500c1c8e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_69b014c3500c1c8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_69B014C3500C1C8E,
        GROUP_NAME,
        "count_rust_what_time_current_time_69b014c3500c1c8e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_69b014c3500c1c8e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_69b014c3500c1c8e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_69b014c3500c1c8e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_69b014c3500c1c8e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_69b014c3500c1c8e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_69b014c3500c1c8e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_69b014c3500c1c8e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_69b014c3500c1c8e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_69b014c3500c1c8e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_69b014c3500c1c8e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_69b014c3500c1c8e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_69b014c3500c1c8e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_69b014c3500c1c8e)]
    fn reference_69b014c3500c1c8e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_69b014c3500c1c8e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6c0a0d9bfb426771(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6C0A0D9BFB426771,
        GROUP_NAME,
        "count_rust_check_gmail_unread_gmail_6c0a0d9bfb426771"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6c0a0d9bfb426771)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6c0a0d9bfb426771)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6c0a0d9bfb426771)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6c0a0d9bfb426771)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6c0a0d9bfb426771)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6c0a0d9bfb426771)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6c0a0d9bfb426771)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6c0a0d9bfb426771)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6c0a0d9bfb426771)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6c0a0d9bfb426771)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6c0a0d9bfb426771)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6c0a0d9bfb426771)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6c0a0d9bfb426771)]
    fn rust_6c0a0d9bfb426771(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6c0a0d9bfb426771"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6c0a0d9bfb426771(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6C0A0D9BFB426771,
        GROUP_NAME,
        "count_rust_check_gmail_unread_gmail_6c0a0d9bfb426771"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6c0a0d9bfb426771)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6c0a0d9bfb426771)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6c0a0d9bfb426771)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6c0a0d9bfb426771)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6c0a0d9bfb426771)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6c0a0d9bfb426771)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6c0a0d9bfb426771)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6c0a0d9bfb426771)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6c0a0d9bfb426771)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6c0a0d9bfb426771)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6c0a0d9bfb426771)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6c0a0d9bfb426771)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6c0a0d9bfb426771)]
    fn reference_6c0a0d9bfb426771(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6c0a0d9bfb426771"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b421edbfaa49aab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7B421EDBFAA49AAB,
        GROUP_NAME,
        "count_rust_fetch_latest_news_latest_7b421edbfaa49aab"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7b421edbfaa49aab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b421edbfaa49aab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b421edbfaa49aab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b421edbfaa49aab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b421edbfaa49aab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b421edbfaa49aab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b421edbfaa49aab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b421edbfaa49aab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b421edbfaa49aab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b421edbfaa49aab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b421edbfaa49aab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b421edbfaa49aab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b421edbfaa49aab)]
    fn rust_7b421edbfaa49aab(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b421edbfaa49aab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b421edbfaa49aab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B421EDBFAA49AAB,
        GROUP_NAME,
        "count_rust_fetch_latest_news_latest_7b421edbfaa49aab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b421edbfaa49aab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b421edbfaa49aab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b421edbfaa49aab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b421edbfaa49aab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b421edbfaa49aab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b421edbfaa49aab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b421edbfaa49aab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b421edbfaa49aab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b421edbfaa49aab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b421edbfaa49aab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b421edbfaa49aab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b421edbfaa49aab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b421edbfaa49aab)]
    fn reference_7b421edbfaa49aab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b421edbfaa49aab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_93a1f2f99646d124(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_93A1F2F99646D124,
        GROUP_NAME,
        "count_rust_tool_mock_mcp_mock_93a1f2f99646d124"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_93a1f2f99646d124)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_93a1f2f99646d124)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_93a1f2f99646d124)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_93a1f2f99646d124)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_93a1f2f99646d124)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_93a1f2f99646d124)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_93a1f2f99646d124)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_93a1f2f99646d124)]
    #[bench::space_run(args = (8usize), setup = setup_rust_93a1f2f99646d124)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_93a1f2f99646d124)]
    #[bench::alternating(args = (10usize), setup = setup_rust_93a1f2f99646d124)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_93a1f2f99646d124)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_93a1f2f99646d124)]
    fn rust_93a1f2f99646d124(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_93a1f2f99646d124"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_93a1f2f99646d124(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_93A1F2F99646D124,
        GROUP_NAME,
        "count_rust_tool_mock_mcp_mock_93a1f2f99646d124"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_93a1f2f99646d124)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_93a1f2f99646d124)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_93a1f2f99646d124)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_93a1f2f99646d124)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_93a1f2f99646d124)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_93a1f2f99646d124)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_93a1f2f99646d124)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_93a1f2f99646d124)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_93a1f2f99646d124)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_93a1f2f99646d124)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_93a1f2f99646d124)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_93a1f2f99646d124)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_93a1f2f99646d124)]
    fn reference_93a1f2f99646d124(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_93a1f2f99646d124"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b253a4b9fb9df07c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B253A4B9FB9DF07C,
        GROUP_NAME,
        "count_rust_batch_time_s_batch_b253a4b9fb9df07c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b253a4b9fb9df07c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b253a4b9fb9df07c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b253a4b9fb9df07c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b253a4b9fb9df07c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b253a4b9fb9df07c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b253a4b9fb9df07c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b253a4b9fb9df07c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b253a4b9fb9df07c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b253a4b9fb9df07c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b253a4b9fb9df07c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b253a4b9fb9df07c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b253a4b9fb9df07c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b253a4b9fb9df07c)]
    fn rust_b253a4b9fb9df07c(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b253a4b9fb9df07c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b253a4b9fb9df07c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B253A4B9FB9DF07C,
        GROUP_NAME,
        "count_rust_batch_time_s_batch_b253a4b9fb9df07c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b253a4b9fb9df07c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b253a4b9fb9df07c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b253a4b9fb9df07c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b253a4b9fb9df07c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b253a4b9fb9df07c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b253a4b9fb9df07c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b253a4b9fb9df07c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b253a4b9fb9df07c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b253a4b9fb9df07c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b253a4b9fb9df07c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b253a4b9fb9df07c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b253a4b9fb9df07c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b253a4b9fb9df07c)]
    fn reference_b253a4b9fb9df07c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b253a4b9fb9df07c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b488e0711fe2c2a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B488E0711FE2C2A7,
        GROUP_NAME,
        "count_rust_you_said_you_would_b488e0711fe2c2a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b488e0711fe2c2a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b488e0711fe2c2a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b488e0711fe2c2a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b488e0711fe2c2a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b488e0711fe2c2a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b488e0711fe2c2a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b488e0711fe2c2a7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b488e0711fe2c2a7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b488e0711fe2c2a7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b488e0711fe2c2a7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b488e0711fe2c2a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b488e0711fe2c2a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b488e0711fe2c2a7)]
    fn rust_b488e0711fe2c2a7(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b488e0711fe2c2a7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b488e0711fe2c2a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B488E0711FE2C2A7,
        GROUP_NAME,
        "count_rust_you_said_you_would_b488e0711fe2c2a7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b488e0711fe2c2a7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b488e0711fe2c2a7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b488e0711fe2c2a7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b488e0711fe2c2a7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b488e0711fe2c2a7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b488e0711fe2c2a7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b488e0711fe2c2a7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b488e0711fe2c2a7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b488e0711fe2c2a7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b488e0711fe2c2a7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b488e0711fe2c2a7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b488e0711fe2c2a7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b488e0711fe2c2a7)]
    fn reference_b488e0711fe2c2a7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b488e0711fe2c2a7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cae365a19ed38b45(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CAE365A19ED38B45,
        GROUP_NAME,
        "count_rust_skill_install_cae365a19ed38b45"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cae365a19ed38b45)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cae365a19ed38b45)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cae365a19ed38b45)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cae365a19ed38b45)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cae365a19ed38b45)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cae365a19ed38b45)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cae365a19ed38b45)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cae365a19ed38b45)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cae365a19ed38b45)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cae365a19ed38b45)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cae365a19ed38b45)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cae365a19ed38b45)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cae365a19ed38b45)]
    fn rust_cae365a19ed38b45(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cae365a19ed38b45"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cae365a19ed38b45(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CAE365A19ED38B45,
        GROUP_NAME,
        "count_rust_skill_install_cae365a19ed38b45"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cae365a19ed38b45)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cae365a19ed38b45)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cae365a19ed38b45)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cae365a19ed38b45)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cae365a19ed38b45)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cae365a19ed38b45)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cae365a19ed38b45)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cae365a19ed38b45)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cae365a19ed38b45)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cae365a19ed38b45)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cae365a19ed38b45)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cae365a19ed38b45)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cae365a19ed38b45)]
    fn reference_cae365a19ed38b45(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cae365a19ed38b45"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dfbab27aca9945f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DFBAB27ACA9945F8,
        GROUP_NAME,
        "count_rust_tool_gmail_returned_the_dfbab27aca9945f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dfbab27aca9945f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dfbab27aca9945f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dfbab27aca9945f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dfbab27aca9945f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dfbab27aca9945f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dfbab27aca9945f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dfbab27aca9945f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dfbab27aca9945f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dfbab27aca9945f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dfbab27aca9945f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dfbab27aca9945f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dfbab27aca9945f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dfbab27aca9945f8)]
    fn rust_dfbab27aca9945f8(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dfbab27aca9945f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dfbab27aca9945f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DFBAB27ACA9945F8,
        GROUP_NAME,
        "count_rust_tool_gmail_returned_the_dfbab27aca9945f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dfbab27aca9945f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dfbab27aca9945f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dfbab27aca9945f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dfbab27aca9945f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dfbab27aca9945f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dfbab27aca9945f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dfbab27aca9945f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dfbab27aca9945f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dfbab27aca9945f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dfbab27aca9945f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dfbab27aca9945f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dfbab27aca9945f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dfbab27aca9945f8)]
    fn reference_dfbab27aca9945f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dfbab27aca9945f8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8fbfc9a01dcca685(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8FBFC9A01DCCA685,
        GROUP_NAME,
        "count_rust_r_n_r_n_8fbfc9a01dcca685"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8fbfc9a01dcca685)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8fbfc9a01dcca685)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8fbfc9a01dcca685)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8fbfc9a01dcca685)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8fbfc9a01dcca685)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8fbfc9a01dcca685)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8fbfc9a01dcca685)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8fbfc9a01dcca685)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8fbfc9a01dcca685)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8fbfc9a01dcca685)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8fbfc9a01dcca685)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8fbfc9a01dcca685)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8fbfc9a01dcca685)]
    fn rust_8fbfc9a01dcca685(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8fbfc9a01dcca685"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8fbfc9a01dcca685(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8FBFC9A01DCCA685,
        GROUP_NAME,
        "count_rust_r_n_r_n_8fbfc9a01dcca685"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8fbfc9a01dcca685)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8fbfc9a01dcca685)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8fbfc9a01dcca685)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8fbfc9a01dcca685)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8fbfc9a01dcca685)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8fbfc9a01dcca685)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8fbfc9a01dcca685)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8fbfc9a01dcca685)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8fbfc9a01dcca685)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8fbfc9a01dcca685)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8fbfc9a01dcca685)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8fbfc9a01dcca685)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8fbfc9a01dcca685)]
    fn reference_8fbfc9a01dcca685(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8fbfc9a01dcca685"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9204bbbafb788611(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9204BBBAFB788611,
        GROUP_NAME,
        "count_rust_refresh_mid_response_slow_9204bbbafb788611"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9204bbbafb788611)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9204bbbafb788611)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9204bbbafb788611)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9204bbbafb788611)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9204bbbafb788611)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9204bbbafb788611)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9204bbbafb788611)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9204bbbafb788611)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9204bbbafb788611)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9204bbbafb788611)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9204bbbafb788611)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9204bbbafb788611)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9204bbbafb788611)]
    fn rust_9204bbbafb788611(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9204bbbafb788611"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9204bbbafb788611(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9204BBBAFB788611,
        GROUP_NAME,
        "count_rust_refresh_mid_response_slow_9204bbbafb788611"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9204bbbafb788611)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9204bbbafb788611)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9204bbbafb788611)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9204bbbafb788611)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9204bbbafb788611)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9204bbbafb788611)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9204bbbafb788611)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9204bbbafb788611)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9204bbbafb788611)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9204bbbafb788611)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9204bbbafb788611)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9204bbbafb788611)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9204bbbafb788611)]
    fn reference_9204bbbafb788611(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9204bbbafb788611"
        );
        std::hint::black_box(result)
    }
    fn setup_native_615ea4a809cec8aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_615EA4A809CEC8AA,
        GROUP_NAME,
        "count_python_pattern_615ea4a809cec8aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_615ea4a809cec8aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_615ea4a809cec8aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_615ea4a809cec8aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_615ea4a809cec8aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_615ea4a809cec8aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_615ea4a809cec8aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_615ea4a809cec8aa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_615ea4a809cec8aa)]
    #[bench::space_run(args = (8usize), setup = setup_native_615ea4a809cec8aa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_615ea4a809cec8aa)]
    #[bench::alternating(args = (10usize), setup = setup_native_615ea4a809cec8aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_615ea4a809cec8aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_615ea4a809cec8aa)]
    fn native_615ea4a809cec8aa(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_615ea4a809cec8aa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_615ea4a809cec8aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_615EA4A809CEC8AA,
        GROUP_NAME,
        "count_rust_pattern_615ea4a809cec8aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_615ea4a809cec8aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_615ea4a809cec8aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_615ea4a809cec8aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_615ea4a809cec8aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_615ea4a809cec8aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_615ea4a809cec8aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_615ea4a809cec8aa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_615ea4a809cec8aa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_615ea4a809cec8aa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_615ea4a809cec8aa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_615ea4a809cec8aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_615ea4a809cec8aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_615ea4a809cec8aa)]
    fn rust_615ea4a809cec8aa(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_615ea4a809cec8aa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_615ea4a809cec8aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_615EA4A809CEC8AA,
        GROUP_NAME,
        "count_rust_pattern_615ea4a809cec8aa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_615ea4a809cec8aa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_615ea4a809cec8aa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_615ea4a809cec8aa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_615ea4a809cec8aa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_615ea4a809cec8aa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_615ea4a809cec8aa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_615ea4a809cec8aa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_615ea4a809cec8aa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_615ea4a809cec8aa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_615ea4a809cec8aa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_615ea4a809cec8aa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_615ea4a809cec8aa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_615ea4a809cec8aa)]
    fn reference_615ea4a809cec8aa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_615ea4a809cec8aa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_54716fb6ec0aecdd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_54716FB6EC0AECDD,
        GROUP_NAME,
        "count_rust_the_level_this_level_54716fb6ec0aecdd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_54716fb6ec0aecdd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_54716fb6ec0aecdd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_54716fb6ec0aecdd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_54716fb6ec0aecdd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_54716fb6ec0aecdd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_54716fb6ec0aecdd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_54716fb6ec0aecdd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_54716fb6ec0aecdd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_54716fb6ec0aecdd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_54716fb6ec0aecdd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_54716fb6ec0aecdd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_54716fb6ec0aecdd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_54716fb6ec0aecdd)]
    fn rust_54716fb6ec0aecdd(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_54716fb6ec0aecdd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_54716fb6ec0aecdd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_54716FB6EC0AECDD,
        GROUP_NAME,
        "count_rust_the_level_this_level_54716fb6ec0aecdd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_54716fb6ec0aecdd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_54716fb6ec0aecdd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_54716fb6ec0aecdd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_54716fb6ec0aecdd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_54716fb6ec0aecdd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_54716fb6ec0aecdd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_54716fb6ec0aecdd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_54716fb6ec0aecdd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_54716fb6ec0aecdd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_54716fb6ec0aecdd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_54716fb6ec0aecdd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_54716fb6ec0aecdd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_54716fb6ec0aecdd)]
    fn reference_54716fb6ec0aecdd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_54716fb6ec0aecdd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7cb03ddcb291908b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7CB03DDCB291908B,
        GROUP_NAME,
        "count_rust_pattern_7cb03ddcb291908b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7cb03ddcb291908b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7cb03ddcb291908b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7cb03ddcb291908b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7cb03ddcb291908b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7cb03ddcb291908b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7cb03ddcb291908b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7cb03ddcb291908b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7cb03ddcb291908b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7cb03ddcb291908b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7cb03ddcb291908b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7cb03ddcb291908b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7cb03ddcb291908b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7cb03ddcb291908b)]
    fn rust_7cb03ddcb291908b(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7cb03ddcb291908b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7cb03ddcb291908b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7CB03DDCB291908B,
        GROUP_NAME,
        "count_rust_pattern_7cb03ddcb291908b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7cb03ddcb291908b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7cb03ddcb291908b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7cb03ddcb291908b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7cb03ddcb291908b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7cb03ddcb291908b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7cb03ddcb291908b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7cb03ddcb291908b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7cb03ddcb291908b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7cb03ddcb291908b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7cb03ddcb291908b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7cb03ddcb291908b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7cb03ddcb291908b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7cb03ddcb291908b)]
    fn reference_7cb03ddcb291908b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7cb03ddcb291908b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_950e108d2f578b16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_950E108D2F578B16,
        GROUP_NAME,
        "count_rust_api_token_key_secret_950e108d2f578b16"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_950e108d2f578b16)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_950e108d2f578b16)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_950e108d2f578b16)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_950e108d2f578b16)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_950e108d2f578b16)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_950e108d2f578b16)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_950e108d2f578b16)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_950e108d2f578b16)]
    #[bench::space_run(args = (8usize), setup = setup_rust_950e108d2f578b16)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_950e108d2f578b16)]
    #[bench::alternating(args = (10usize), setup = setup_rust_950e108d2f578b16)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_950e108d2f578b16)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_950e108d2f578b16)]
    fn rust_950e108d2f578b16(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_950e108d2f578b16"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_950e108d2f578b16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_950E108D2F578B16,
        GROUP_NAME,
        "count_rust_api_token_key_secret_950e108d2f578b16"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_950e108d2f578b16)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_950e108d2f578b16)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_950e108d2f578b16)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_950e108d2f578b16)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_950e108d2f578b16)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_950e108d2f578b16)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_950e108d2f578b16)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_950e108d2f578b16)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_950e108d2f578b16)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_950e108d2f578b16)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_950e108d2f578b16)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_950e108d2f578b16)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_950e108d2f578b16)]
    fn reference_950e108d2f578b16(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_950e108d2f578b16"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_488b1769d0ecc2db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_488B1769D0ECC2DB,
        GROUP_NAME,
        "count_rust_api_token_key_secret_488b1769d0ecc2db"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_488b1769d0ecc2db)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_488b1769d0ecc2db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_488b1769d0ecc2db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_488b1769d0ecc2db)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_488b1769d0ecc2db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_488b1769d0ecc2db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_488b1769d0ecc2db)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_488b1769d0ecc2db)]
    #[bench::space_run(args = (8usize), setup = setup_rust_488b1769d0ecc2db)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_488b1769d0ecc2db)]
    #[bench::alternating(args = (10usize), setup = setup_rust_488b1769d0ecc2db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_488b1769d0ecc2db)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_488b1769d0ecc2db)]
    fn rust_488b1769d0ecc2db(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_488b1769d0ecc2db"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_488b1769d0ecc2db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_488B1769D0ECC2DB,
        GROUP_NAME,
        "count_rust_api_token_key_secret_488b1769d0ecc2db"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_488b1769d0ecc2db)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_488b1769d0ecc2db)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_488b1769d0ecc2db)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_488b1769d0ecc2db)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_488b1769d0ecc2db)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_488b1769d0ecc2db)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_488b1769d0ecc2db)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_488b1769d0ecc2db)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_488b1769d0ecc2db)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_488b1769d0ecc2db)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_488b1769d0ecc2db)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_488b1769d0ecc2db)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_488b1769d0ecc2db)]
    fn reference_488b1769d0ecc2db(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_488b1769d0ecc2db"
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
                criterion::BenchmarkId::new(NATIVE_810823A52D12ABED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_810823a52d12abed(regime);
                    bencher.iter(|| native_810823a52d12abed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_810823A52D12ABED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_810823a52d12abed(regime);
                    bencher.iter(|| rust_810823a52d12abed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_810823A52D12ABED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_810823a52d12abed(regime);
                    bencher.iter(|| reference_810823a52d12abed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F745AD4D0213E9F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f745ad4d0213e9f7(regime);
                    bencher.iter(|| rust_f745ad4d0213e9f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F745AD4D0213E9F7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f745ad4d0213e9f7(regime);
                    bencher.iter(|| reference_f745ad4d0213e9f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_91DB5242326F2E5F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_91db5242326f2e5f(regime);
                    bencher.iter(|| rust_91db5242326f2e5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_91DB5242326F2E5F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_91db5242326f2e5f(regime);
                    bencher.iter(|| reference_91db5242326f2e5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_29C9CE539B9772E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_29c9ce539b9772e5(regime);
                    bencher.iter(|| rust_29c9ce539b9772e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_29C9CE539B9772E5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_29c9ce539b9772e5(regime);
                    bencher.iter(|| reference_29c9ce539b9772e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_867B4A7881EECCFF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_867b4a7881eeccff(regime);
                    bencher.iter(|| rust_867b4a7881eeccff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_867B4A7881EECCFF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_867b4a7881eeccff(regime);
                    bencher.iter(|| reference_867b4a7881eeccff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3B65F60F0F2B596B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3b65f60f0f2b596b(regime);
                    bencher.iter(|| rust_3b65f60f0f2b596b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3B65F60F0F2B596B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3b65f60f0f2b596b(regime);
                    bencher.iter(|| reference_3b65f60f0f2b596b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6EFB4D413DCE86C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6efb4d413dce86c6(regime);
                    bencher.iter(|| rust_6efb4d413dce86c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6EFB4D413DCE86C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6efb4d413dce86c6(regime);
                    bencher.iter(|| reference_6efb4d413dce86c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F3282B3972FA9DA2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f3282b3972fa9da2(regime);
                    bencher.iter(|| rust_f3282b3972fa9da2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F3282B3972FA9DA2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f3282b3972fa9da2(regime);
                    bencher.iter(|| reference_f3282b3972fa9da2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_343BA1E6AC3B76FD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_343ba1e6ac3b76fd(regime);
                    bencher.iter(|| rust_343ba1e6ac3b76fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_343BA1E6AC3B76FD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_343ba1e6ac3b76fd(regime);
                    bencher.iter(|| reference_343ba1e6ac3b76fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5EB1198739E30C0B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5eb1198739e30c0b(regime);
                    bencher.iter(|| rust_5eb1198739e30c0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5EB1198739E30C0B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5eb1198739e30c0b(regime);
                    bencher.iter(|| reference_5eb1198739e30c0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_69B014C3500C1C8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_69b014c3500c1c8e(regime);
                    bencher.iter(|| rust_69b014c3500c1c8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_69B014C3500C1C8E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_69b014c3500c1c8e(regime);
                    bencher.iter(|| reference_69b014c3500c1c8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6C0A0D9BFB426771.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6c0a0d9bfb426771(regime);
                    bencher.iter(|| rust_6c0a0d9bfb426771(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6C0A0D9BFB426771.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6c0a0d9bfb426771(regime);
                    bencher.iter(|| reference_6c0a0d9bfb426771(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B421EDBFAA49AAB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b421edbfaa49aab(regime);
                    bencher.iter(|| rust_7b421edbfaa49aab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B421EDBFAA49AAB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b421edbfaa49aab(regime);
                    bencher.iter(|| reference_7b421edbfaa49aab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_93A1F2F99646D124.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_93a1f2f99646d124(regime);
                    bencher.iter(|| rust_93a1f2f99646d124(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_93A1F2F99646D124.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_93a1f2f99646d124(regime);
                    bencher.iter(|| reference_93a1f2f99646d124(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B253A4B9FB9DF07C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b253a4b9fb9df07c(regime);
                    bencher.iter(|| rust_b253a4b9fb9df07c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B253A4B9FB9DF07C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b253a4b9fb9df07c(regime);
                    bencher.iter(|| reference_b253a4b9fb9df07c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B488E0711FE2C2A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b488e0711fe2c2a7(regime);
                    bencher.iter(|| rust_b488e0711fe2c2a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B488E0711FE2C2A7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b488e0711fe2c2a7(regime);
                    bencher.iter(|| reference_b488e0711fe2c2a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CAE365A19ED38B45.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cae365a19ed38b45(regime);
                    bencher.iter(|| rust_cae365a19ed38b45(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CAE365A19ED38B45.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cae365a19ed38b45(regime);
                    bencher.iter(|| reference_cae365a19ed38b45(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DFBAB27ACA9945F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dfbab27aca9945f8(regime);
                    bencher.iter(|| rust_dfbab27aca9945f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DFBAB27ACA9945F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dfbab27aca9945f8(regime);
                    bencher.iter(|| reference_dfbab27aca9945f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8FBFC9A01DCCA685.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8fbfc9a01dcca685(regime);
                    bencher.iter(|| rust_8fbfc9a01dcca685(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8FBFC9A01DCCA685.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8fbfc9a01dcca685(regime);
                    bencher.iter(|| reference_8fbfc9a01dcca685(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9204BBBAFB788611.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9204bbbafb788611(regime);
                    bencher.iter(|| rust_9204bbbafb788611(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9204BBBAFB788611.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9204bbbafb788611(regime);
                    bencher.iter(|| reference_9204bbbafb788611(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_615EA4A809CEC8AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_615ea4a809cec8aa(regime);
                    bencher.iter(|| native_615ea4a809cec8aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_615EA4A809CEC8AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_615ea4a809cec8aa(regime);
                    bencher.iter(|| rust_615ea4a809cec8aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_615EA4A809CEC8AA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_615ea4a809cec8aa(regime);
                    bencher.iter(|| reference_615ea4a809cec8aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_54716FB6EC0AECDD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_54716fb6ec0aecdd(regime);
                    bencher.iter(|| rust_54716fb6ec0aecdd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_54716FB6EC0AECDD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_54716fb6ec0aecdd(regime);
                    bencher.iter(|| reference_54716fb6ec0aecdd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7CB03DDCB291908B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7cb03ddcb291908b(regime);
                    bencher.iter(|| rust_7cb03ddcb291908b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7CB03DDCB291908B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7cb03ddcb291908b(regime);
                    bencher.iter(|| reference_7cb03ddcb291908b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_950E108D2F578B16.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_950e108d2f578b16(regime);
                    bencher.iter(|| rust_950e108d2f578b16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_950E108D2F578B16.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_950e108d2f578b16(regime);
                    bencher.iter(|| reference_950e108d2f578b16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_488B1769D0ECC2DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_488b1769d0ecc2db(regime);
                    bencher.iter(|| rust_488b1769d0ecc2db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_488B1769D0ECC2DB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_488b1769d0ecc2db(regime);
                    bencher.iter(|| reference_488b1769d0ecc2db(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_810823A52D12ABED , RUST_810823A52D12ABED , REFERENCE_810823A52D12ABED , RUST_F745AD4D0213E9F7 , REFERENCE_F745AD4D0213E9F7 , RUST_91DB5242326F2E5F , REFERENCE_91DB5242326F2E5F , RUST_29C9CE539B9772E5 , REFERENCE_29C9CE539B9772E5 , RUST_867B4A7881EECCFF , REFERENCE_867B4A7881EECCFF , RUST_3B65F60F0F2B596B , REFERENCE_3B65F60F0F2B596B , RUST_6EFB4D413DCE86C6 , REFERENCE_6EFB4D413DCE86C6 , RUST_F3282B3972FA9DA2 , REFERENCE_F3282B3972FA9DA2 , RUST_343BA1E6AC3B76FD , REFERENCE_343BA1E6AC3B76FD , RUST_5EB1198739E30C0B , REFERENCE_5EB1198739E30C0B , RUST_69B014C3500C1C8E , REFERENCE_69B014C3500C1C8E , RUST_6C0A0D9BFB426771 , REFERENCE_6C0A0D9BFB426771 , RUST_7B421EDBFAA49AAB , REFERENCE_7B421EDBFAA49AAB , RUST_93A1F2F99646D124 , REFERENCE_93A1F2F99646D124 , RUST_B253A4B9FB9DF07C , REFERENCE_B253A4B9FB9DF07C , RUST_B488E0711FE2C2A7 , REFERENCE_B488E0711FE2C2A7 , RUST_CAE365A19ED38B45 , REFERENCE_CAE365A19ED38B45 , RUST_DFBAB27ACA9945F8 , REFERENCE_DFBAB27ACA9945F8 , RUST_8FBFC9A01DCCA685 , REFERENCE_8FBFC9A01DCCA685 , RUST_9204BBBAFB788611 , REFERENCE_9204BBBAFB788611 , NATIVE_615EA4A809CEC8AA , RUST_615EA4A809CEC8AA , REFERENCE_615EA4A809CEC8AA , RUST_54716FB6EC0AECDD , REFERENCE_54716FB6EC0AECDD , RUST_7CB03DDCB291908B , REFERENCE_7CB03DDCB291908B , RUST_950E108D2F578B16 , REFERENCE_950E108D2F578B16 , RUST_488B1769D0ECC2DB , REFERENCE_488B1769D0ECC2DB] , } , } ,);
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
