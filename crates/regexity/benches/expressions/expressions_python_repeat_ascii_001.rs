//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_repeat_ascii_001";
regexity::regex!(
    Native0,
    "name '(?P<symbol>[A-Za-z_][A-Za-z0-9_]*)' is not defined",
    dialect = Python
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "name '(?P<symbol>[A-Za-z_][A-Za-z0-9_]*)' is not defined",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "\\{(?P<var>[_a-zA-Z][_a-zA-Z0-9]*)\\}",
    dialect = Python
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "\\{(?P<var>[_a-zA-Z][_a-zA-Z0-9]*)\\}",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "version ([0-9]+\\.[0-9]+\\.[0-9]+)",
    dialect = Python
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "version ([0-9]+\\.[0-9]+\\.[0-9]+)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "PARTUUID=([0-9A-Fa-f]{8}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{12})",
    dialect = Python
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "PARTUUID=([0-9A-Fa-f]{8}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{12})",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\$([0-9.,]*[0-9])", dialect = Python);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\$([0-9.,]*[0-9])", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "The answer is (\\-?[0-9\\.\\,]+)",
    dialect = Python
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "The answer is (\\-?[0-9\\.\\,]+)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "reborn create automation rename target (?P<label>[a-z0-9_-]+)",
    dialect = Python
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "reborn create automation rename target (?P<label>[a-z0-9_-]+)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "make approval post (?P<label>[a-z0-9_-]+)",
    dialect = Python
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "make approval post (?P<label>[a-z0-9_-]+)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "reborn write approval file (?P<label>[a-z0-9_-]+)",
    dialect = Python
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "reborn write approval file (?P<label>[a-z0-9_-]+)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "PATCHLEVEL = ([0-9]+)", dialect = Python);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "PATCHLEVEL = ([0-9]+)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "Wall-clock time \\(sec\\): ([0-9.]+)",
    dialect = Python
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "Wall-clock time \\(sec\\): ([0-9.]+)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "User-CPU time \\(sec\\): ([0-9.]+)",
    dialect = Python
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "User-CPU time \\(sec\\): ([0-9.]+)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "https://github\\.com/(?P<owner>[0-9a-zA-Z_-]+)/(?P<repo>[0-9a-zA-Z_-]+)",
    dialect = Python
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "https://github\\.com/(?P<owner>[0-9a-zA-Z_-]+)/(?P<repo>[0-9a-zA-Z_-]+)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "create a github issue in (?P<owner>[A-Za-z0-9_.-]+)/(?P<repo>[A-Za-z0-9_.-]+) titled",
    dialect = Python
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "create a github issue in (?P<owner>[A-Za-z0-9_.-]+)/(?P<repo>[A-Za-z0-9_.-]+) titled",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "\\[CANARY-WORKFLOW-(?P<key>[a-z_0-9]+)\\]",
    dialect = Python
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "\\[CANARY-WORKFLOW-(?P<key>[a-z_0-9]+)\\]",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "<!-- cr-comment:v1:([0-9a-f]+) -->",
    dialect = Python
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "<!-- cr-comment:v1:([0-9a-f]+) -->", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "\\\\\\[([a-zA-Z]+)\\]", dialect = Python);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "\\\\\\[([a-zA-Z]+)\\]", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "<options\\.([a-zA-Z0-9_]+)>", dialect = Python);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "<options\\.([a-zA-Z0-9_]+)>", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "POETRY_REPOSITORIES_(?P<name>[A-Z_]+)_URL",
    dialect = Python
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "POETRY_REPOSITORIES_(?P<name>[A-Z_]+)_URL",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "\"name\":\"mcp__([a-zA-Z0-9_-]+)__",
    dialect = Python
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\"name\":\"mcp__([a-zA-Z0-9_-]+)__", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "/livereload/([0-9]+)/[0-9]+", dialect = Python);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "/livereload/([0-9]+)/[0-9]+", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "\"Checksum\": \"([0-9a-fA-F]{64})\"",
    dialect = Python
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "\"Checksum\": \"([0-9a-fA-F]{64})\"",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "MAJOR=([0-9]{2,3})\\n", dialect = Python);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "MAJOR=([0-9]{2,3})\\n", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\*\\*([0-9]*)", dialect = Python);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\*\\*([0-9]*)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "#\\\\(\\\\*)([!])", dialect = Python);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "#\\\\(\\\\*)([!])", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "create full[- ]job owner routine (?P<name>[a-z0-9][a-z0-9_-]*)",
    dialect = Python
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "create full[- ]job owner routine (?P<name>[a-z0-9][a-z0-9_-]*)",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "create looping full[- ]job owner routine (?P<name>[a-z0-9][a-z0-9_-]*)",
    dialect = Python
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "create looping full[- ]job owner routine (?P<name>[a-z0-9][a-z0-9_-]*)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "object at 0x[0-9A-Fa-f]+", dialect = Python);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "object at 0x[0-9A-Fa-f]+", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "@[0-9a-f\\-,]{36,}", dialect = Python);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "@[0-9a-f\\-,]{36,}", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "0x[0-9A-Fa-f]+", dialect = Python);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "0x[0-9A-Fa-f]+", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "R[0-9]+", dialect = Python);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "R[0-9]+", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "\\+0x[0-9a-fA-F]+", dialect = Python);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "\\+0x[0-9a-fA-F]+", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 13573usize,
        id: "5a11ace275d22f2a",
        pattern: "name '(?P<symbol>[A-Za-z_][A-Za-z0-9_]*)' is not defined",
        engine: "Python re",
        url: "https://github.com/sympy/sympy/blob/5746517ff8774ae6a1de9c4addd23be77161c7f8/sympy/interactive/session.py#L210",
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
        index: 8458usize,
        id: "715535963b85bc28",
        pattern: "\\{(?P<var>[_a-zA-Z][_a-zA-Z0-9]*)\\}",
        engine: "Python re",
        url: "https://github.com/aio-libs/aiohttp/blob/eb38b3cad06db0111bcfc637fae5bc6dfaa88ae9/aiohttp/web_urldispatcher.py#L403",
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
        index: 15459usize,
        id: "19b911539901cc25",
        pattern: "version ([0-9]+\\.[0-9]+\\.[0-9]+)",
        engine: "Python re",
        url: "https://github.com/snorkel-marlin-repos/mlflow_mlflow_pr_17191_b199c9f3-27bd-485e-9b50-d912d583ac0e/blob/be944fa1ac403a5e932c06d8ac85c88299c02c5e/mlflow/rfunc/backend.py#L31",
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
        index: 15573usize,
        id: "50f7368fa5d8e1e6",
        pattern: "PARTUUID=([0-9A-Fa-f]{8}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{12})",
        engine: "Python re",
        url: "https://github.com/niallsmart/dhb-ax-buildroot/blob/d1a5d1d36e361bfe6a5312c8c38c22ab50835a2a/tools/dvr_config.py#L24",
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
        index: 6251usize,
        id: "2e6a71f5f0e60924",
        pattern: "\\$([0-9.,]*[0-9])",
        engine: "Python regex",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/models/clvp/number_normalizer.py#L210",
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
        index: 15050usize,
        id: "733861e274b52ca0",
        pattern: "The answer is (\\-?[0-9\\.\\,]+)",
        engine: "Python re",
        url: "https://github.com/waterhorse1/LLM_Tree_Search/blob/5d48fdf31d1f6973166d4f6cb77566cad46400c6/tsllm/envs/gsm8k/env.py#L8",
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
        index: 15204usize,
        id: "20e3012d1266fc32",
        pattern: "reborn create automation rename target (?P<label>[a-z0-9_-]+)",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L57",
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
        index: 15233usize,
        id: "564268d0ecf26fbb",
        pattern: "make approval post (?P<label>[a-z0-9_-]+)",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L383",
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
        index: 15203usize,
        id: "6e7d13242626dff6",
        pattern: "reborn write approval file (?P<label>[a-z0-9_-]+)",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L53",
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
        index: 5048usize,
        id: "e58b652ed6ed29d2",
        pattern: "PATCHLEVEL = ([0-9]+)",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/facts/system/distribution.py#L311",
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
        index: 15039usize,
        id: "e963ba2a0d3bba6d",
        pattern: "Wall-clock time \\(sec\\): ([0-9.]+)",
        engine: "Python re",
        url: "https://github.com/Xilinx/fpga24_routing_contest/blob/f86cb48769466601b9f8d70ae000fa7bae39b3d8/compute-score.py#L40",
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
        index: 15040usize,
        id: "faada485f13fa6a6",
        pattern: "User-CPU time \\(sec\\): ([0-9.]+)",
        engine: "Python re",
        url: "https://github.com/Xilinx/fpga24_routing_contest/blob/f86cb48769466601b9f8d70ae000fa7bae39b3d8/compute-score.py#L41",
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
        index: 13393usize,
        id: "7e49647c815b78d9",
        pattern: "https://github\\.com/(?P<owner>[0-9a-zA-Z_-]+)/(?P<repo>[0-9a-zA-Z_-]+)",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/devscripts/update_requirements.py#L677",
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
        index: 15188usize,
        id: "f8b4bad5ba522a8b",
        pattern: "create a github issue in (?P<owner>[A-Za-z0-9_.-]+)/(?P<repo>[A-Za-z0-9_.-]+) titled",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L152",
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
        index: 15240usize,
        id: "06351c6bb5f1c43b",
        pattern: "\\[CANARY-WORKFLOW-(?P<key>[a-z_0-9]+)\\]",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L621",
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
        index: 15479usize,
        id: "2926812d5aa2c58c",
        pattern: "<!-- cr-comment:v1:([0-9a-f]+) -->",
        engine: "Python re",
        url: "https://github.com/nanase/claude-skills/blob/0d752060e7f7b2a3a792494088bdb4ad04a69a06/plugins/flow/skills/pr-review-loop/scripts/pr_findings.py#L15",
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
        index: 7530usize,
        id: "544e83cd1b0631d3",
        pattern: "\\\\\\[([a-zA-Z]+)\\]",
        engine: "Python re",
        url: "https://github.com/sympy/sympy/blob/5746517ff8774ae6a1de9c4addd23be77161c7f8/sympy/parsing/mathematica.py#L1638",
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
        index: 15334usize,
        id: "cc6cd8522f922510",
        pattern: "<options\\.([a-zA-Z0-9_]+)>",
        engine: "Python re",
        url: "https://github.com/shakfu/buildgen/blob/f33732d177702ac20e8b4151b6b231952673a699/src/buildgen/cli/commands.py#L640",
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
        index: 5057usize,
        id: "d97cfe87909335ef",
        pattern: "POETRY_REPOSITORIES_(?P<name>[A-Z_]+)_URL",
        engine: "Python re",
        url: "https://github.com/python-poetry/poetry/blob/5370f1397073fb885f2ad80816d03fc07c81c978/src/poetry/config/config.py#L250",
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
        index: 15446usize,
        id: "eb35e23e57e9e5c0",
        pattern: "\"name\":\"mcp__([a-zA-Z0-9_-]+)__",
        engine: "Python re",
        url: "https://github.com/kuhyx/testsAndMisc/blob/d255288e06eb9df3b71eb05a13ab70350a34fecc/python_pkg/token_audit/unused.py#L22",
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
        index: 3638usize,
        id: "af38ff661b76b912",
        pattern: "/livereload/([0-9]+)/[0-9]+",
        engine: "Python re",
        url: "https://github.com/mkdocs/mkdocs/blob/2862536793b3c67d9d83c33e0dd6d50a791928f8/mkdocs/livereload/__init__.py#L270",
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
        index: 14903usize,
        id: "06b38974e118a4c1",
        pattern: "\"Checksum\": \"([0-9a-fA-F]{64})\"",
        engine: "Python re",
        url: "https://github.com/philz1337x/clarity-upscaler/blob/cfbdb842c6c839c8e97741722b8cf9a4b7662d98/modules/sysinfo.py#L58",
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
        index: 15562usize,
        id: "7d09502fa80948dd",
        pattern: "MAJOR=([0-9]{2,3})\\n",
        engine: "Python re",
        url: "https://github.com/nwjs/chromium.src/blob/ff3a0fee33accb70b2ad36a27eb5e6dd7c4a7a06/tools/metrics/histograms/generate_expired_histograms_array.py#L36",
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
        index: 6562usize,
        id: "64a8446b275d7390",
        pattern: "\\*\\*([0-9]*)",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/lib/_polynomial_impl.py#L1067",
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
        index: 15036usize,
        id: "7fdcfe04b70e1e17",
        pattern: "#\\\\(\\\\*)([!])",
        engine: "Python re",
        url: "https://github.com/aradi/fypp/blob/fc255be56ee2b0ad5833ecb567a477db2cc61167/src/fypp.py#L137",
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
        index: 15250usize,
        id: "2b134f880468d1ce",
        pattern: "create full[- ]job owner routine (?P<name>[a-z0-9][a-z0-9_-]*)",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L715",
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
        index: 15251usize,
        id: "6b0d8624cf02f9d8",
        pattern: "create looping full[- ]job owner routine (?P<name>[a-z0-9][a-z0-9_-]*)",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L729",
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
        index: 13594usize,
        id: "1396f750abc5b8c0",
        pattern: "object at 0x[0-9A-Fa-f]+",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/model_debugging_utils.py#L45",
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
        index: 4546usize,
        id: "18778e9082a02125",
        pattern: "@[0-9a-f\\-,]{36,}",
        engine: "Python re",
        url: "https://github.com/mitmproxy/mitmproxy/blob/2ac5b089d953585c66026a53f678270e094e48e5/mitmproxy/addons/view.py#L465",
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
        index: 15567usize,
        id: "3561f18bff2ff284",
        pattern: "0x[0-9A-Fa-f]+",
        engine: "Python re",
        url: "https://github.com/niallsmart/dhb-ax-buildroot/blob/d1a5d1d36e361bfe6a5312c8c38c22ab50835a2a/tools/dvr_config.py#L18",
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
        index: 14945usize,
        id: "5d4833abba9d13a4",
        pattern: "R[0-9]+",
        engine: "Python re",
        url: "https://github.com/allenai/lumos/blob/146dd9d61bb295582e9e432980f60b9ff4ecfe5c/eval/gsm/utils.py#L79",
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
        index: 15079usize,
        id: "a3d1bdc8b001b2c9",
        pattern: "\\+0x[0-9a-fA-F]+",
        engine: "Python re",
        url: "https://github.com/AliceO2Group/AliceO2/blob/6747eeff720192f0379066e3d328267ecb654d35/Framework/Core/scripts/hyperloop-perf-server/perf_mcp_server.py#L45",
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
    fn setup_rust_5a11ace275d22f2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5A11ACE275D22F2A,
        GROUP_NAME,
        "count_rust_name_p_symbol_a_5a11ace275d22f2a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5a11ace275d22f2a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5a11ace275d22f2a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5a11ace275d22f2a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5a11ace275d22f2a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5a11ace275d22f2a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5a11ace275d22f2a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5a11ace275d22f2a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5a11ace275d22f2a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5a11ace275d22f2a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5a11ace275d22f2a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5a11ace275d22f2a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5a11ace275d22f2a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5a11ace275d22f2a)]
    fn rust_5a11ace275d22f2a(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5a11ace275d22f2a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5a11ace275d22f2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5A11ACE275D22F2A,
        GROUP_NAME,
        "count_rust_name_p_symbol_a_5a11ace275d22f2a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5a11ace275d22f2a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5a11ace275d22f2a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5a11ace275d22f2a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5a11ace275d22f2a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5a11ace275d22f2a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5a11ace275d22f2a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5a11ace275d22f2a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5a11ace275d22f2a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5a11ace275d22f2a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5a11ace275d22f2a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5a11ace275d22f2a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5a11ace275d22f2a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5a11ace275d22f2a)]
    fn reference_5a11ace275d22f2a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5a11ace275d22f2a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_715535963b85bc28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_715535963B85BC28,
        GROUP_NAME,
        "count_python_p_var_a_za_715535963b85bc28"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_715535963b85bc28)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_715535963b85bc28)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_715535963b85bc28)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_715535963b85bc28)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_715535963b85bc28)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_715535963b85bc28)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_715535963b85bc28)]
    #[bench::zero_run(args = (7usize), setup = setup_native_715535963b85bc28)]
    #[bench::space_run(args = (8usize), setup = setup_native_715535963b85bc28)]
    #[bench::newline_run(args = (9usize), setup = setup_native_715535963b85bc28)]
    #[bench::alternating(args = (10usize), setup = setup_native_715535963b85bc28)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_715535963b85bc28)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_715535963b85bc28)]
    fn native_715535963b85bc28(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_715535963b85bc28"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_715535963b85bc28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_715535963B85BC28,
        GROUP_NAME,
        "count_rust_p_var_a_za_715535963b85bc28"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_715535963b85bc28)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_715535963b85bc28)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_715535963b85bc28)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_715535963b85bc28)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_715535963b85bc28)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_715535963b85bc28)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_715535963b85bc28)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_715535963b85bc28)]
    #[bench::space_run(args = (8usize), setup = setup_rust_715535963b85bc28)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_715535963b85bc28)]
    #[bench::alternating(args = (10usize), setup = setup_rust_715535963b85bc28)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_715535963b85bc28)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_715535963b85bc28)]
    fn rust_715535963b85bc28(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_715535963b85bc28"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_715535963b85bc28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_715535963B85BC28,
        GROUP_NAME,
        "count_rust_p_var_a_za_715535963b85bc28"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_715535963b85bc28)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_715535963b85bc28)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_715535963b85bc28)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_715535963b85bc28)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_715535963b85bc28)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_715535963b85bc28)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_715535963b85bc28)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_715535963b85bc28)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_715535963b85bc28)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_715535963b85bc28)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_715535963b85bc28)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_715535963b85bc28)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_715535963b85bc28)]
    fn reference_715535963b85bc28(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_715535963b85bc28"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_19b911539901cc25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_19B911539901CC25,
        GROUP_NAME,
        "count_rust_version_0_9_0_19b911539901cc25"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_19b911539901cc25)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_19b911539901cc25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_19b911539901cc25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_19b911539901cc25)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_19b911539901cc25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_19b911539901cc25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_19b911539901cc25)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_19b911539901cc25)]
    #[bench::space_run(args = (8usize), setup = setup_rust_19b911539901cc25)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_19b911539901cc25)]
    #[bench::alternating(args = (10usize), setup = setup_rust_19b911539901cc25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_19b911539901cc25)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_19b911539901cc25)]
    fn rust_19b911539901cc25(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_19b911539901cc25"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_19b911539901cc25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_19B911539901CC25,
        GROUP_NAME,
        "count_rust_version_0_9_0_19b911539901cc25"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_19b911539901cc25)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_19b911539901cc25)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_19b911539901cc25)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_19b911539901cc25)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_19b911539901cc25)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_19b911539901cc25)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_19b911539901cc25)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_19b911539901cc25)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_19b911539901cc25)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_19b911539901cc25)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_19b911539901cc25)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_19b911539901cc25)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_19b911539901cc25)]
    fn reference_19b911539901cc25(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_19b911539901cc25"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_50f7368fa5d8e1e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_50F7368FA5D8E1E6,
        GROUP_NAME,
        "count_rust_partuuid_0_9a_fa_50f7368fa5d8e1e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_50f7368fa5d8e1e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_50f7368fa5d8e1e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_50f7368fa5d8e1e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_50f7368fa5d8e1e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_50f7368fa5d8e1e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_50f7368fa5d8e1e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_50f7368fa5d8e1e6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_50f7368fa5d8e1e6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_50f7368fa5d8e1e6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_50f7368fa5d8e1e6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_50f7368fa5d8e1e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_50f7368fa5d8e1e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_50f7368fa5d8e1e6)]
    fn rust_50f7368fa5d8e1e6(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_50f7368fa5d8e1e6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_50f7368fa5d8e1e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_50F7368FA5D8E1E6,
        GROUP_NAME,
        "count_rust_partuuid_0_9a_fa_50f7368fa5d8e1e6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_50f7368fa5d8e1e6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_50f7368fa5d8e1e6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_50f7368fa5d8e1e6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_50f7368fa5d8e1e6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_50f7368fa5d8e1e6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_50f7368fa5d8e1e6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_50f7368fa5d8e1e6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_50f7368fa5d8e1e6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_50f7368fa5d8e1e6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_50f7368fa5d8e1e6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_50f7368fa5d8e1e6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_50f7368fa5d8e1e6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_50f7368fa5d8e1e6)]
    fn reference_50f7368fa5d8e1e6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_50f7368fa5d8e1e6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2e6a71f5f0e60924(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2E6A71F5F0E60924,
        GROUP_NAME,
        "count_python_0_9_0_9_2e6a71f5f0e60924"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2e6a71f5f0e60924)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2e6a71f5f0e60924)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2e6a71f5f0e60924)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2e6a71f5f0e60924)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2e6a71f5f0e60924)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2e6a71f5f0e60924)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2e6a71f5f0e60924)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2e6a71f5f0e60924)]
    #[bench::space_run(args = (8usize), setup = setup_native_2e6a71f5f0e60924)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2e6a71f5f0e60924)]
    #[bench::alternating(args = (10usize), setup = setup_native_2e6a71f5f0e60924)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2e6a71f5f0e60924)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2e6a71f5f0e60924)]
    fn native_2e6a71f5f0e60924(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2e6a71f5f0e60924"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2e6a71f5f0e60924(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2E6A71F5F0E60924,
        GROUP_NAME,
        "count_rust_0_9_0_9_2e6a71f5f0e60924"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2e6a71f5f0e60924)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2e6a71f5f0e60924)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2e6a71f5f0e60924)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2e6a71f5f0e60924)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2e6a71f5f0e60924)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2e6a71f5f0e60924)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2e6a71f5f0e60924)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2e6a71f5f0e60924)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2e6a71f5f0e60924)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2e6a71f5f0e60924)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2e6a71f5f0e60924)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2e6a71f5f0e60924)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2e6a71f5f0e60924)]
    fn rust_2e6a71f5f0e60924(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2e6a71f5f0e60924"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2e6a71f5f0e60924(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2E6A71F5F0E60924,
        GROUP_NAME,
        "count_rust_0_9_0_9_2e6a71f5f0e60924"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2e6a71f5f0e60924)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2e6a71f5f0e60924)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2e6a71f5f0e60924)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2e6a71f5f0e60924)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2e6a71f5f0e60924)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2e6a71f5f0e60924)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2e6a71f5f0e60924)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2e6a71f5f0e60924)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2e6a71f5f0e60924)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2e6a71f5f0e60924)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2e6a71f5f0e60924)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2e6a71f5f0e60924)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2e6a71f5f0e60924)]
    fn reference_2e6a71f5f0e60924(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2e6a71f5f0e60924"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_733861e274b52ca0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_733861E274B52CA0,
        GROUP_NAME,
        "count_rust_the_answer_is_0_733861e274b52ca0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_733861e274b52ca0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_733861e274b52ca0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_733861e274b52ca0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_733861e274b52ca0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_733861e274b52ca0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_733861e274b52ca0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_733861e274b52ca0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_733861e274b52ca0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_733861e274b52ca0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_733861e274b52ca0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_733861e274b52ca0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_733861e274b52ca0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_733861e274b52ca0)]
    fn rust_733861e274b52ca0(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_733861e274b52ca0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_733861e274b52ca0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_733861E274B52CA0,
        GROUP_NAME,
        "count_rust_the_answer_is_0_733861e274b52ca0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_733861e274b52ca0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_733861e274b52ca0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_733861e274b52ca0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_733861e274b52ca0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_733861e274b52ca0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_733861e274b52ca0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_733861e274b52ca0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_733861e274b52ca0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_733861e274b52ca0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_733861e274b52ca0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_733861e274b52ca0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_733861e274b52ca0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_733861e274b52ca0)]
    fn reference_733861e274b52ca0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_733861e274b52ca0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_20e3012d1266fc32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_20E3012D1266FC32,
        GROUP_NAME,
        "count_rust_reborn_create_automation_ren_20e3012d1266fc32"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_20e3012d1266fc32)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_20e3012d1266fc32)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_20e3012d1266fc32)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_20e3012d1266fc32)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_20e3012d1266fc32)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_20e3012d1266fc32)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_20e3012d1266fc32)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_20e3012d1266fc32)]
    #[bench::space_run(args = (8usize), setup = setup_rust_20e3012d1266fc32)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_20e3012d1266fc32)]
    #[bench::alternating(args = (10usize), setup = setup_rust_20e3012d1266fc32)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_20e3012d1266fc32)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_20e3012d1266fc32)]
    fn rust_20e3012d1266fc32(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_20e3012d1266fc32"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_20e3012d1266fc32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_20E3012D1266FC32,
        GROUP_NAME,
        "count_rust_reborn_create_automation_ren_20e3012d1266fc32"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_20e3012d1266fc32)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_20e3012d1266fc32)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_20e3012d1266fc32)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_20e3012d1266fc32)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_20e3012d1266fc32)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_20e3012d1266fc32)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_20e3012d1266fc32)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_20e3012d1266fc32)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_20e3012d1266fc32)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_20e3012d1266fc32)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_20e3012d1266fc32)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_20e3012d1266fc32)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_20e3012d1266fc32)]
    fn reference_20e3012d1266fc32(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_20e3012d1266fc32"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_564268d0ecf26fbb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_564268D0ECF26FBB,
        GROUP_NAME,
        "count_rust_make_approval_post_p_564268d0ecf26fbb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_564268d0ecf26fbb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_564268d0ecf26fbb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_564268d0ecf26fbb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_564268d0ecf26fbb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_564268d0ecf26fbb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_564268d0ecf26fbb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_564268d0ecf26fbb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_564268d0ecf26fbb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_564268d0ecf26fbb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_564268d0ecf26fbb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_564268d0ecf26fbb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_564268d0ecf26fbb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_564268d0ecf26fbb)]
    fn rust_564268d0ecf26fbb(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_564268d0ecf26fbb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_564268d0ecf26fbb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_564268D0ECF26FBB,
        GROUP_NAME,
        "count_rust_make_approval_post_p_564268d0ecf26fbb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_564268d0ecf26fbb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_564268d0ecf26fbb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_564268d0ecf26fbb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_564268d0ecf26fbb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_564268d0ecf26fbb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_564268d0ecf26fbb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_564268d0ecf26fbb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_564268d0ecf26fbb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_564268d0ecf26fbb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_564268d0ecf26fbb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_564268d0ecf26fbb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_564268d0ecf26fbb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_564268d0ecf26fbb)]
    fn reference_564268d0ecf26fbb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_564268d0ecf26fbb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6e7d13242626dff6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6E7D13242626DFF6,
        GROUP_NAME,
        "count_rust_reborn_write_approval_file_6e7d13242626dff6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6e7d13242626dff6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6e7d13242626dff6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6e7d13242626dff6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6e7d13242626dff6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6e7d13242626dff6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6e7d13242626dff6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6e7d13242626dff6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6e7d13242626dff6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6e7d13242626dff6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6e7d13242626dff6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6e7d13242626dff6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6e7d13242626dff6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6e7d13242626dff6)]
    fn rust_6e7d13242626dff6(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6e7d13242626dff6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6e7d13242626dff6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6E7D13242626DFF6,
        GROUP_NAME,
        "count_rust_reborn_write_approval_file_6e7d13242626dff6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6e7d13242626dff6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6e7d13242626dff6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6e7d13242626dff6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6e7d13242626dff6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6e7d13242626dff6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6e7d13242626dff6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6e7d13242626dff6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6e7d13242626dff6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6e7d13242626dff6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6e7d13242626dff6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6e7d13242626dff6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6e7d13242626dff6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6e7d13242626dff6)]
    fn reference_6e7d13242626dff6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6e7d13242626dff6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e58b652ed6ed29d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E58B652ED6ED29D2,
        GROUP_NAME,
        "count_rust_patchlevel_0_9_e58b652ed6ed29d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e58b652ed6ed29d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e58b652ed6ed29d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e58b652ed6ed29d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e58b652ed6ed29d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e58b652ed6ed29d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e58b652ed6ed29d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e58b652ed6ed29d2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e58b652ed6ed29d2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e58b652ed6ed29d2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e58b652ed6ed29d2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e58b652ed6ed29d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e58b652ed6ed29d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e58b652ed6ed29d2)]
    fn rust_e58b652ed6ed29d2(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e58b652ed6ed29d2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e58b652ed6ed29d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E58B652ED6ED29D2,
        GROUP_NAME,
        "count_rust_patchlevel_0_9_e58b652ed6ed29d2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e58b652ed6ed29d2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e58b652ed6ed29d2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e58b652ed6ed29d2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e58b652ed6ed29d2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e58b652ed6ed29d2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e58b652ed6ed29d2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e58b652ed6ed29d2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e58b652ed6ed29d2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e58b652ed6ed29d2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e58b652ed6ed29d2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e58b652ed6ed29d2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e58b652ed6ed29d2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e58b652ed6ed29d2)]
    fn reference_e58b652ed6ed29d2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e58b652ed6ed29d2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e963ba2a0d3bba6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E963BA2A0D3BBA6D,
        GROUP_NAME,
        "count_rust_wall_clock_time_sec_e963ba2a0d3bba6d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e963ba2a0d3bba6d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e963ba2a0d3bba6d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e963ba2a0d3bba6d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e963ba2a0d3bba6d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e963ba2a0d3bba6d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e963ba2a0d3bba6d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e963ba2a0d3bba6d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e963ba2a0d3bba6d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e963ba2a0d3bba6d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e963ba2a0d3bba6d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e963ba2a0d3bba6d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e963ba2a0d3bba6d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e963ba2a0d3bba6d)]
    fn rust_e963ba2a0d3bba6d(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e963ba2a0d3bba6d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e963ba2a0d3bba6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E963BA2A0D3BBA6D,
        GROUP_NAME,
        "count_rust_wall_clock_time_sec_e963ba2a0d3bba6d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e963ba2a0d3bba6d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e963ba2a0d3bba6d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e963ba2a0d3bba6d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e963ba2a0d3bba6d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e963ba2a0d3bba6d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e963ba2a0d3bba6d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e963ba2a0d3bba6d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e963ba2a0d3bba6d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e963ba2a0d3bba6d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e963ba2a0d3bba6d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e963ba2a0d3bba6d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e963ba2a0d3bba6d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e963ba2a0d3bba6d)]
    fn reference_e963ba2a0d3bba6d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e963ba2a0d3bba6d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_faada485f13fa6a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FAADA485F13FA6A6,
        GROUP_NAME,
        "count_rust_user_cpu_time_sec_faada485f13fa6a6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_faada485f13fa6a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_faada485f13fa6a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_faada485f13fa6a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_faada485f13fa6a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_faada485f13fa6a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_faada485f13fa6a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_faada485f13fa6a6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_faada485f13fa6a6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_faada485f13fa6a6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_faada485f13fa6a6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_faada485f13fa6a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_faada485f13fa6a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_faada485f13fa6a6)]
    fn rust_faada485f13fa6a6(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_faada485f13fa6a6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_faada485f13fa6a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FAADA485F13FA6A6,
        GROUP_NAME,
        "count_rust_user_cpu_time_sec_faada485f13fa6a6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_faada485f13fa6a6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_faada485f13fa6a6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_faada485f13fa6a6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_faada485f13fa6a6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_faada485f13fa6a6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_faada485f13fa6a6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_faada485f13fa6a6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_faada485f13fa6a6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_faada485f13fa6a6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_faada485f13fa6a6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_faada485f13fa6a6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_faada485f13fa6a6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_faada485f13fa6a6)]
    fn reference_faada485f13fa6a6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_faada485f13fa6a6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7e49647c815b78d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7E49647C815B78D9,
        GROUP_NAME,
        "count_rust_https_github_com_p_7e49647c815b78d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7e49647c815b78d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7e49647c815b78d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7e49647c815b78d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7e49647c815b78d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7e49647c815b78d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7e49647c815b78d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7e49647c815b78d9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7e49647c815b78d9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7e49647c815b78d9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7e49647c815b78d9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7e49647c815b78d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7e49647c815b78d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7e49647c815b78d9)]
    fn rust_7e49647c815b78d9(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7e49647c815b78d9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7e49647c815b78d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7E49647C815B78D9,
        GROUP_NAME,
        "count_rust_https_github_com_p_7e49647c815b78d9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7e49647c815b78d9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7e49647c815b78d9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7e49647c815b78d9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7e49647c815b78d9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7e49647c815b78d9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7e49647c815b78d9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7e49647c815b78d9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7e49647c815b78d9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7e49647c815b78d9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7e49647c815b78d9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7e49647c815b78d9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7e49647c815b78d9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7e49647c815b78d9)]
    fn reference_7e49647c815b78d9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7e49647c815b78d9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f8b4bad5ba522a8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F8B4BAD5BA522A8B,
        GROUP_NAME,
        "count_rust_create_a_github_issue_f8b4bad5ba522a8b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f8b4bad5ba522a8b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f8b4bad5ba522a8b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f8b4bad5ba522a8b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f8b4bad5ba522a8b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f8b4bad5ba522a8b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f8b4bad5ba522a8b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f8b4bad5ba522a8b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f8b4bad5ba522a8b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f8b4bad5ba522a8b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f8b4bad5ba522a8b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f8b4bad5ba522a8b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f8b4bad5ba522a8b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f8b4bad5ba522a8b)]
    fn rust_f8b4bad5ba522a8b(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f8b4bad5ba522a8b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f8b4bad5ba522a8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F8B4BAD5BA522A8B,
        GROUP_NAME,
        "count_rust_create_a_github_issue_f8b4bad5ba522a8b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f8b4bad5ba522a8b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f8b4bad5ba522a8b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f8b4bad5ba522a8b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f8b4bad5ba522a8b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f8b4bad5ba522a8b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f8b4bad5ba522a8b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f8b4bad5ba522a8b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f8b4bad5ba522a8b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f8b4bad5ba522a8b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f8b4bad5ba522a8b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f8b4bad5ba522a8b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f8b4bad5ba522a8b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f8b4bad5ba522a8b)]
    fn reference_f8b4bad5ba522a8b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f8b4bad5ba522a8b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_06351c6bb5f1c43b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_06351C6BB5F1C43B,
        GROUP_NAME,
        "count_rust_canary_workflow_p_key_06351c6bb5f1c43b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_06351c6bb5f1c43b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_06351c6bb5f1c43b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_06351c6bb5f1c43b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_06351c6bb5f1c43b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_06351c6bb5f1c43b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_06351c6bb5f1c43b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_06351c6bb5f1c43b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_06351c6bb5f1c43b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_06351c6bb5f1c43b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_06351c6bb5f1c43b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_06351c6bb5f1c43b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_06351c6bb5f1c43b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_06351c6bb5f1c43b)]
    fn rust_06351c6bb5f1c43b(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_06351c6bb5f1c43b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_06351c6bb5f1c43b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_06351C6BB5F1C43B,
        GROUP_NAME,
        "count_rust_canary_workflow_p_key_06351c6bb5f1c43b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_06351c6bb5f1c43b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_06351c6bb5f1c43b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_06351c6bb5f1c43b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_06351c6bb5f1c43b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_06351c6bb5f1c43b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_06351c6bb5f1c43b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_06351c6bb5f1c43b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_06351c6bb5f1c43b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_06351c6bb5f1c43b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_06351c6bb5f1c43b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_06351c6bb5f1c43b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_06351c6bb5f1c43b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_06351c6bb5f1c43b)]
    fn reference_06351c6bb5f1c43b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_06351c6bb5f1c43b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2926812d5aa2c58c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2926812D5AA2C58C,
        GROUP_NAME,
        "count_rust_cr_comment_v1_0_2926812d5aa2c58c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2926812d5aa2c58c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2926812d5aa2c58c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2926812d5aa2c58c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2926812d5aa2c58c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2926812d5aa2c58c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2926812d5aa2c58c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2926812d5aa2c58c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2926812d5aa2c58c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2926812d5aa2c58c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2926812d5aa2c58c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2926812d5aa2c58c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2926812d5aa2c58c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2926812d5aa2c58c)]
    fn rust_2926812d5aa2c58c(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2926812d5aa2c58c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2926812d5aa2c58c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2926812D5AA2C58C,
        GROUP_NAME,
        "count_rust_cr_comment_v1_0_2926812d5aa2c58c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2926812d5aa2c58c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2926812d5aa2c58c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2926812d5aa2c58c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2926812d5aa2c58c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2926812d5aa2c58c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2926812d5aa2c58c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2926812d5aa2c58c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2926812d5aa2c58c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2926812d5aa2c58c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2926812d5aa2c58c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2926812d5aa2c58c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2926812d5aa2c58c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2926812d5aa2c58c)]
    fn reference_2926812d5aa2c58c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2926812d5aa2c58c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_544e83cd1b0631d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_544E83CD1B0631D3,
        GROUP_NAME,
        "count_rust_a_za_z_544e83cd1b0631d3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_544e83cd1b0631d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_544e83cd1b0631d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_544e83cd1b0631d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_544e83cd1b0631d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_544e83cd1b0631d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_544e83cd1b0631d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_544e83cd1b0631d3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_544e83cd1b0631d3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_544e83cd1b0631d3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_544e83cd1b0631d3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_544e83cd1b0631d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_544e83cd1b0631d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_544e83cd1b0631d3)]
    fn rust_544e83cd1b0631d3(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_544e83cd1b0631d3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_544e83cd1b0631d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_544E83CD1B0631D3,
        GROUP_NAME,
        "count_rust_a_za_z_544e83cd1b0631d3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_544e83cd1b0631d3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_544e83cd1b0631d3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_544e83cd1b0631d3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_544e83cd1b0631d3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_544e83cd1b0631d3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_544e83cd1b0631d3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_544e83cd1b0631d3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_544e83cd1b0631d3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_544e83cd1b0631d3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_544e83cd1b0631d3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_544e83cd1b0631d3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_544e83cd1b0631d3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_544e83cd1b0631d3)]
    fn reference_544e83cd1b0631d3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_544e83cd1b0631d3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc6cd8522f922510(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CC6CD8522F922510,
        GROUP_NAME,
        "count_rust_options_a_za_z0_cc6cd8522f922510"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cc6cd8522f922510)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc6cd8522f922510)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc6cd8522f922510)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc6cd8522f922510)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc6cd8522f922510)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc6cd8522f922510)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc6cd8522f922510)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc6cd8522f922510)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc6cd8522f922510)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc6cd8522f922510)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc6cd8522f922510)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc6cd8522f922510)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc6cd8522f922510)]
    fn rust_cc6cd8522f922510(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc6cd8522f922510"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc6cd8522f922510(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC6CD8522F922510,
        GROUP_NAME,
        "count_rust_options_a_za_z0_cc6cd8522f922510"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc6cd8522f922510)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc6cd8522f922510)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc6cd8522f922510)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc6cd8522f922510)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc6cd8522f922510)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc6cd8522f922510)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc6cd8522f922510)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc6cd8522f922510)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc6cd8522f922510)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc6cd8522f922510)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc6cd8522f922510)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc6cd8522f922510)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc6cd8522f922510)]
    fn reference_cc6cd8522f922510(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc6cd8522f922510"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d97cfe87909335ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D97CFE87909335EF,
        GROUP_NAME,
        "count_rust_poetry_repositories_p_name_d97cfe87909335ef"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d97cfe87909335ef)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d97cfe87909335ef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d97cfe87909335ef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d97cfe87909335ef)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d97cfe87909335ef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d97cfe87909335ef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d97cfe87909335ef)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d97cfe87909335ef)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d97cfe87909335ef)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d97cfe87909335ef)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d97cfe87909335ef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d97cfe87909335ef)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d97cfe87909335ef)]
    fn rust_d97cfe87909335ef(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d97cfe87909335ef"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d97cfe87909335ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D97CFE87909335EF,
        GROUP_NAME,
        "count_rust_poetry_repositories_p_name_d97cfe87909335ef"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d97cfe87909335ef)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d97cfe87909335ef)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d97cfe87909335ef)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d97cfe87909335ef)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d97cfe87909335ef)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d97cfe87909335ef)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d97cfe87909335ef)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d97cfe87909335ef)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d97cfe87909335ef)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d97cfe87909335ef)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d97cfe87909335ef)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d97cfe87909335ef)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d97cfe87909335ef)]
    fn reference_d97cfe87909335ef(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d97cfe87909335ef"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eb35e23e57e9e5c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EB35E23E57E9E5C0,
        GROUP_NAME,
        "count_rust_name_mcp_a_za_eb35e23e57e9e5c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eb35e23e57e9e5c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eb35e23e57e9e5c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eb35e23e57e9e5c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eb35e23e57e9e5c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eb35e23e57e9e5c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eb35e23e57e9e5c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eb35e23e57e9e5c0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eb35e23e57e9e5c0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eb35e23e57e9e5c0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eb35e23e57e9e5c0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eb35e23e57e9e5c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eb35e23e57e9e5c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eb35e23e57e9e5c0)]
    fn rust_eb35e23e57e9e5c0(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eb35e23e57e9e5c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eb35e23e57e9e5c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EB35E23E57E9E5C0,
        GROUP_NAME,
        "count_rust_name_mcp_a_za_eb35e23e57e9e5c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eb35e23e57e9e5c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eb35e23e57e9e5c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eb35e23e57e9e5c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eb35e23e57e9e5c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eb35e23e57e9e5c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eb35e23e57e9e5c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eb35e23e57e9e5c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eb35e23e57e9e5c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eb35e23e57e9e5c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eb35e23e57e9e5c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eb35e23e57e9e5c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eb35e23e57e9e5c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eb35e23e57e9e5c0)]
    fn reference_eb35e23e57e9e5c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eb35e23e57e9e5c0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_af38ff661b76b912(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AF38FF661B76B912,
        GROUP_NAME,
        "count_rust_livereload_0_9_0_af38ff661b76b912"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_af38ff661b76b912)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_af38ff661b76b912)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_af38ff661b76b912)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_af38ff661b76b912)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_af38ff661b76b912)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_af38ff661b76b912)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_af38ff661b76b912)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_af38ff661b76b912)]
    #[bench::space_run(args = (8usize), setup = setup_rust_af38ff661b76b912)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_af38ff661b76b912)]
    #[bench::alternating(args = (10usize), setup = setup_rust_af38ff661b76b912)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_af38ff661b76b912)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_af38ff661b76b912)]
    fn rust_af38ff661b76b912(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_af38ff661b76b912"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af38ff661b76b912(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF38FF661B76B912,
        GROUP_NAME,
        "count_rust_livereload_0_9_0_af38ff661b76b912"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af38ff661b76b912)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af38ff661b76b912)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af38ff661b76b912)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af38ff661b76b912)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af38ff661b76b912)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af38ff661b76b912)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af38ff661b76b912)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af38ff661b76b912)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af38ff661b76b912)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af38ff661b76b912)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af38ff661b76b912)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af38ff661b76b912)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af38ff661b76b912)]
    fn reference_af38ff661b76b912(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af38ff661b76b912"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_06b38974e118a4c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_06B38974E118A4C1,
        GROUP_NAME,
        "count_rust_checksum_0_9a_fa_06b38974e118a4c1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_06b38974e118a4c1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_06b38974e118a4c1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_06b38974e118a4c1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_06b38974e118a4c1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_06b38974e118a4c1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_06b38974e118a4c1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_06b38974e118a4c1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_06b38974e118a4c1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_06b38974e118a4c1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_06b38974e118a4c1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_06b38974e118a4c1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_06b38974e118a4c1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_06b38974e118a4c1)]
    fn rust_06b38974e118a4c1(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_06b38974e118a4c1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_06b38974e118a4c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_06B38974E118A4C1,
        GROUP_NAME,
        "count_rust_checksum_0_9a_fa_06b38974e118a4c1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_06b38974e118a4c1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_06b38974e118a4c1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_06b38974e118a4c1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_06b38974e118a4c1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_06b38974e118a4c1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_06b38974e118a4c1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_06b38974e118a4c1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_06b38974e118a4c1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_06b38974e118a4c1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_06b38974e118a4c1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_06b38974e118a4c1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_06b38974e118a4c1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_06b38974e118a4c1)]
    fn reference_06b38974e118a4c1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_06b38974e118a4c1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7d09502fa80948dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7D09502FA80948DD,
        GROUP_NAME,
        "count_rust_major_0_9_2_7d09502fa80948dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7d09502fa80948dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7d09502fa80948dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7d09502fa80948dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7d09502fa80948dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7d09502fa80948dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7d09502fa80948dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7d09502fa80948dd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7d09502fa80948dd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7d09502fa80948dd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7d09502fa80948dd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7d09502fa80948dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7d09502fa80948dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7d09502fa80948dd)]
    fn rust_7d09502fa80948dd(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7d09502fa80948dd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7d09502fa80948dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7D09502FA80948DD,
        GROUP_NAME,
        "count_rust_major_0_9_2_7d09502fa80948dd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7d09502fa80948dd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7d09502fa80948dd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7d09502fa80948dd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7d09502fa80948dd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7d09502fa80948dd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7d09502fa80948dd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7d09502fa80948dd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7d09502fa80948dd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7d09502fa80948dd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7d09502fa80948dd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7d09502fa80948dd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7d09502fa80948dd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7d09502fa80948dd)]
    fn reference_7d09502fa80948dd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7d09502fa80948dd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_64a8446b275d7390(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_64A8446B275D7390, GROUP_NAME, "count_rust_0_9_64a8446b275d7390")]
    #[bench::empty(args = (0usize), setup = setup_rust_64a8446b275d7390)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_64a8446b275d7390)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_64a8446b275d7390)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_64a8446b275d7390)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_64a8446b275d7390)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_64a8446b275d7390)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_64a8446b275d7390)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_64a8446b275d7390)]
    #[bench::space_run(args = (8usize), setup = setup_rust_64a8446b275d7390)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_64a8446b275d7390)]
    #[bench::alternating(args = (10usize), setup = setup_rust_64a8446b275d7390)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_64a8446b275d7390)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_64a8446b275d7390)]
    fn rust_64a8446b275d7390(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_64a8446b275d7390"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_64a8446b275d7390(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_64A8446B275D7390,
        GROUP_NAME,
        "count_rust_0_9_64a8446b275d7390"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_64a8446b275d7390)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_64a8446b275d7390)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_64a8446b275d7390)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_64a8446b275d7390)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_64a8446b275d7390)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_64a8446b275d7390)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_64a8446b275d7390)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_64a8446b275d7390)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_64a8446b275d7390)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_64a8446b275d7390)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_64a8446b275d7390)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_64a8446b275d7390)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_64a8446b275d7390)]
    fn reference_64a8446b275d7390(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_64a8446b275d7390"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7fdcfe04b70e1e17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7FDCFE04B70E1E17,
        GROUP_NAME,
        "count_rust_pattern_7fdcfe04b70e1e17"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7fdcfe04b70e1e17)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7fdcfe04b70e1e17)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7fdcfe04b70e1e17)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7fdcfe04b70e1e17)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7fdcfe04b70e1e17)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7fdcfe04b70e1e17)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7fdcfe04b70e1e17)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7fdcfe04b70e1e17)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7fdcfe04b70e1e17)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7fdcfe04b70e1e17)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7fdcfe04b70e1e17)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7fdcfe04b70e1e17)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7fdcfe04b70e1e17)]
    fn rust_7fdcfe04b70e1e17(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7fdcfe04b70e1e17"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7fdcfe04b70e1e17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7FDCFE04B70E1E17,
        GROUP_NAME,
        "count_rust_pattern_7fdcfe04b70e1e17"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7fdcfe04b70e1e17)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7fdcfe04b70e1e17)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7fdcfe04b70e1e17)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7fdcfe04b70e1e17)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7fdcfe04b70e1e17)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7fdcfe04b70e1e17)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7fdcfe04b70e1e17)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7fdcfe04b70e1e17)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7fdcfe04b70e1e17)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7fdcfe04b70e1e17)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7fdcfe04b70e1e17)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7fdcfe04b70e1e17)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7fdcfe04b70e1e17)]
    fn reference_7fdcfe04b70e1e17(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7fdcfe04b70e1e17"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2b134f880468d1ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2B134F880468D1CE,
        GROUP_NAME,
        "count_rust_create_full_job_owner_2b134f880468d1ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2b134f880468d1ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2b134f880468d1ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2b134f880468d1ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2b134f880468d1ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2b134f880468d1ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2b134f880468d1ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2b134f880468d1ce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2b134f880468d1ce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2b134f880468d1ce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2b134f880468d1ce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2b134f880468d1ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2b134f880468d1ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2b134f880468d1ce)]
    fn rust_2b134f880468d1ce(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2b134f880468d1ce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2b134f880468d1ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2B134F880468D1CE,
        GROUP_NAME,
        "count_rust_create_full_job_owner_2b134f880468d1ce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2b134f880468d1ce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2b134f880468d1ce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2b134f880468d1ce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2b134f880468d1ce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2b134f880468d1ce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2b134f880468d1ce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2b134f880468d1ce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2b134f880468d1ce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2b134f880468d1ce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2b134f880468d1ce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2b134f880468d1ce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2b134f880468d1ce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2b134f880468d1ce)]
    fn reference_2b134f880468d1ce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2b134f880468d1ce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6b0d8624cf02f9d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6B0D8624CF02F9D8,
        GROUP_NAME,
        "count_rust_create_looping_full_job_6b0d8624cf02f9d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6b0d8624cf02f9d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6b0d8624cf02f9d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6b0d8624cf02f9d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6b0d8624cf02f9d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6b0d8624cf02f9d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6b0d8624cf02f9d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6b0d8624cf02f9d8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6b0d8624cf02f9d8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6b0d8624cf02f9d8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6b0d8624cf02f9d8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6b0d8624cf02f9d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6b0d8624cf02f9d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6b0d8624cf02f9d8)]
    fn rust_6b0d8624cf02f9d8(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6b0d8624cf02f9d8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6b0d8624cf02f9d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6B0D8624CF02F9D8,
        GROUP_NAME,
        "count_rust_create_looping_full_job_6b0d8624cf02f9d8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6b0d8624cf02f9d8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6b0d8624cf02f9d8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6b0d8624cf02f9d8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6b0d8624cf02f9d8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6b0d8624cf02f9d8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6b0d8624cf02f9d8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6b0d8624cf02f9d8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6b0d8624cf02f9d8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6b0d8624cf02f9d8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6b0d8624cf02f9d8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6b0d8624cf02f9d8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6b0d8624cf02f9d8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6b0d8624cf02f9d8)]
    fn reference_6b0d8624cf02f9d8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6b0d8624cf02f9d8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1396f750abc5b8c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1396F750ABC5B8C0,
        GROUP_NAME,
        "count_rust_object_at_0x_0_1396f750abc5b8c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1396f750abc5b8c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1396f750abc5b8c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1396f750abc5b8c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1396f750abc5b8c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1396f750abc5b8c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1396f750abc5b8c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1396f750abc5b8c0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1396f750abc5b8c0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1396f750abc5b8c0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1396f750abc5b8c0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1396f750abc5b8c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1396f750abc5b8c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1396f750abc5b8c0)]
    fn rust_1396f750abc5b8c0(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1396f750abc5b8c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1396f750abc5b8c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1396F750ABC5B8C0,
        GROUP_NAME,
        "count_rust_object_at_0x_0_1396f750abc5b8c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1396f750abc5b8c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1396f750abc5b8c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1396f750abc5b8c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1396f750abc5b8c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1396f750abc5b8c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1396f750abc5b8c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1396f750abc5b8c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1396f750abc5b8c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1396f750abc5b8c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1396f750abc5b8c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1396f750abc5b8c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1396f750abc5b8c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1396f750abc5b8c0)]
    fn reference_1396f750abc5b8c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1396f750abc5b8c0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_18778e9082a02125(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_18778E9082A02125,
        GROUP_NAME,
        "count_rust_0_9a_f_36_18778e9082a02125"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_18778e9082a02125)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_18778e9082a02125)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_18778e9082a02125)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_18778e9082a02125)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_18778e9082a02125)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_18778e9082a02125)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_18778e9082a02125)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_18778e9082a02125)]
    #[bench::space_run(args = (8usize), setup = setup_rust_18778e9082a02125)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_18778e9082a02125)]
    #[bench::alternating(args = (10usize), setup = setup_rust_18778e9082a02125)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_18778e9082a02125)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_18778e9082a02125)]
    fn rust_18778e9082a02125(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_18778e9082a02125"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_18778e9082a02125(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_18778E9082A02125,
        GROUP_NAME,
        "count_rust_0_9a_f_36_18778e9082a02125"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_18778e9082a02125)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_18778e9082a02125)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_18778e9082a02125)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_18778e9082a02125)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_18778e9082a02125)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_18778e9082a02125)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_18778e9082a02125)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_18778e9082a02125)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_18778e9082a02125)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_18778e9082a02125)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_18778e9082a02125)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_18778e9082a02125)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_18778e9082a02125)]
    fn reference_18778e9082a02125(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_18778e9082a02125"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3561f18bff2ff284(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3561F18BFF2FF284,
        GROUP_NAME,
        "count_rust_0x_0_9a_fa_3561f18bff2ff284"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3561f18bff2ff284)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3561f18bff2ff284)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3561f18bff2ff284)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3561f18bff2ff284)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3561f18bff2ff284)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3561f18bff2ff284)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3561f18bff2ff284)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3561f18bff2ff284)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3561f18bff2ff284)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3561f18bff2ff284)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3561f18bff2ff284)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3561f18bff2ff284)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3561f18bff2ff284)]
    fn rust_3561f18bff2ff284(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3561f18bff2ff284"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3561f18bff2ff284(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3561F18BFF2FF284,
        GROUP_NAME,
        "count_rust_0x_0_9a_fa_3561f18bff2ff284"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3561f18bff2ff284)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3561f18bff2ff284)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3561f18bff2ff284)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3561f18bff2ff284)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3561f18bff2ff284)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3561f18bff2ff284)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3561f18bff2ff284)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3561f18bff2ff284)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3561f18bff2ff284)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3561f18bff2ff284)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3561f18bff2ff284)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3561f18bff2ff284)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3561f18bff2ff284)]
    fn reference_3561f18bff2ff284(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3561f18bff2ff284"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5d4833abba9d13a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5D4833ABBA9D13A4, GROUP_NAME, "count_rust_r_0_9_5d4833abba9d13a4")]
    #[bench::empty(args = (0usize), setup = setup_rust_5d4833abba9d13a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5d4833abba9d13a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5d4833abba9d13a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5d4833abba9d13a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5d4833abba9d13a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5d4833abba9d13a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5d4833abba9d13a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5d4833abba9d13a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5d4833abba9d13a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5d4833abba9d13a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5d4833abba9d13a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5d4833abba9d13a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5d4833abba9d13a4)]
    fn rust_5d4833abba9d13a4(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5d4833abba9d13a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5d4833abba9d13a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5D4833ABBA9D13A4,
        GROUP_NAME,
        "count_rust_r_0_9_5d4833abba9d13a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5d4833abba9d13a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5d4833abba9d13a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5d4833abba9d13a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5d4833abba9d13a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5d4833abba9d13a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5d4833abba9d13a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5d4833abba9d13a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5d4833abba9d13a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5d4833abba9d13a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5d4833abba9d13a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5d4833abba9d13a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5d4833abba9d13a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5d4833abba9d13a4)]
    fn reference_5d4833abba9d13a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5d4833abba9d13a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a3d1bdc8b001b2c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A3D1BDC8B001B2C9,
        GROUP_NAME,
        "count_rust_0x_0_9a_fa_a3d1bdc8b001b2c9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a3d1bdc8b001b2c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a3d1bdc8b001b2c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a3d1bdc8b001b2c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a3d1bdc8b001b2c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a3d1bdc8b001b2c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a3d1bdc8b001b2c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a3d1bdc8b001b2c9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a3d1bdc8b001b2c9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a3d1bdc8b001b2c9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a3d1bdc8b001b2c9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a3d1bdc8b001b2c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a3d1bdc8b001b2c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a3d1bdc8b001b2c9)]
    fn rust_a3d1bdc8b001b2c9(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a3d1bdc8b001b2c9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a3d1bdc8b001b2c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A3D1BDC8B001B2C9,
        GROUP_NAME,
        "count_rust_0x_0_9a_fa_a3d1bdc8b001b2c9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a3d1bdc8b001b2c9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a3d1bdc8b001b2c9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a3d1bdc8b001b2c9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a3d1bdc8b001b2c9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a3d1bdc8b001b2c9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a3d1bdc8b001b2c9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a3d1bdc8b001b2c9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a3d1bdc8b001b2c9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a3d1bdc8b001b2c9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a3d1bdc8b001b2c9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a3d1bdc8b001b2c9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a3d1bdc8b001b2c9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a3d1bdc8b001b2c9)]
    fn reference_a3d1bdc8b001b2c9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a3d1bdc8b001b2c9"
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
                criterion::BenchmarkId::new(RUST_5A11ACE275D22F2A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5a11ace275d22f2a(regime);
                    bencher.iter(|| rust_5a11ace275d22f2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5A11ACE275D22F2A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5a11ace275d22f2a(regime);
                    bencher.iter(|| reference_5a11ace275d22f2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_715535963B85BC28.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_715535963b85bc28(regime);
                    bencher.iter(|| native_715535963b85bc28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_715535963B85BC28.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_715535963b85bc28(regime);
                    bencher.iter(|| rust_715535963b85bc28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_715535963B85BC28.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_715535963b85bc28(regime);
                    bencher.iter(|| reference_715535963b85bc28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_19B911539901CC25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_19b911539901cc25(regime);
                    bencher.iter(|| rust_19b911539901cc25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_19B911539901CC25.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_19b911539901cc25(regime);
                    bencher.iter(|| reference_19b911539901cc25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_50F7368FA5D8E1E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_50f7368fa5d8e1e6(regime);
                    bencher.iter(|| rust_50f7368fa5d8e1e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_50F7368FA5D8E1E6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_50f7368fa5d8e1e6(regime);
                    bencher.iter(|| reference_50f7368fa5d8e1e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2E6A71F5F0E60924.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2e6a71f5f0e60924(regime);
                    bencher.iter(|| native_2e6a71f5f0e60924(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2E6A71F5F0E60924.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2e6a71f5f0e60924(regime);
                    bencher.iter(|| rust_2e6a71f5f0e60924(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2E6A71F5F0E60924.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2e6a71f5f0e60924(regime);
                    bencher.iter(|| reference_2e6a71f5f0e60924(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_733861E274B52CA0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_733861e274b52ca0(regime);
                    bencher.iter(|| rust_733861e274b52ca0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_733861E274B52CA0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_733861e274b52ca0(regime);
                    bencher.iter(|| reference_733861e274b52ca0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_20E3012D1266FC32.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_20e3012d1266fc32(regime);
                    bencher.iter(|| rust_20e3012d1266fc32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_20E3012D1266FC32.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_20e3012d1266fc32(regime);
                    bencher.iter(|| reference_20e3012d1266fc32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_564268D0ECF26FBB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_564268d0ecf26fbb(regime);
                    bencher.iter(|| rust_564268d0ecf26fbb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_564268D0ECF26FBB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_564268d0ecf26fbb(regime);
                    bencher.iter(|| reference_564268d0ecf26fbb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6E7D13242626DFF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6e7d13242626dff6(regime);
                    bencher.iter(|| rust_6e7d13242626dff6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6E7D13242626DFF6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6e7d13242626dff6(regime);
                    bencher.iter(|| reference_6e7d13242626dff6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E58B652ED6ED29D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e58b652ed6ed29d2(regime);
                    bencher.iter(|| rust_e58b652ed6ed29d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E58B652ED6ED29D2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e58b652ed6ed29d2(regime);
                    bencher.iter(|| reference_e58b652ed6ed29d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E963BA2A0D3BBA6D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e963ba2a0d3bba6d(regime);
                    bencher.iter(|| rust_e963ba2a0d3bba6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E963BA2A0D3BBA6D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e963ba2a0d3bba6d(regime);
                    bencher.iter(|| reference_e963ba2a0d3bba6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FAADA485F13FA6A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_faada485f13fa6a6(regime);
                    bencher.iter(|| rust_faada485f13fa6a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FAADA485F13FA6A6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_faada485f13fa6a6(regime);
                    bencher.iter(|| reference_faada485f13fa6a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7E49647C815B78D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7e49647c815b78d9(regime);
                    bencher.iter(|| rust_7e49647c815b78d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7E49647C815B78D9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7e49647c815b78d9(regime);
                    bencher.iter(|| reference_7e49647c815b78d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F8B4BAD5BA522A8B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f8b4bad5ba522a8b(regime);
                    bencher.iter(|| rust_f8b4bad5ba522a8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F8B4BAD5BA522A8B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f8b4bad5ba522a8b(regime);
                    bencher.iter(|| reference_f8b4bad5ba522a8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_06351C6BB5F1C43B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_06351c6bb5f1c43b(regime);
                    bencher.iter(|| rust_06351c6bb5f1c43b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_06351C6BB5F1C43B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_06351c6bb5f1c43b(regime);
                    bencher.iter(|| reference_06351c6bb5f1c43b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2926812D5AA2C58C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2926812d5aa2c58c(regime);
                    bencher.iter(|| rust_2926812d5aa2c58c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2926812D5AA2C58C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2926812d5aa2c58c(regime);
                    bencher.iter(|| reference_2926812d5aa2c58c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_544E83CD1B0631D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_544e83cd1b0631d3(regime);
                    bencher.iter(|| rust_544e83cd1b0631d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_544E83CD1B0631D3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_544e83cd1b0631d3(regime);
                    bencher.iter(|| reference_544e83cd1b0631d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC6CD8522F922510.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc6cd8522f922510(regime);
                    bencher.iter(|| rust_cc6cd8522f922510(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC6CD8522F922510.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc6cd8522f922510(regime);
                    bencher.iter(|| reference_cc6cd8522f922510(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D97CFE87909335EF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d97cfe87909335ef(regime);
                    bencher.iter(|| rust_d97cfe87909335ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D97CFE87909335EF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d97cfe87909335ef(regime);
                    bencher.iter(|| reference_d97cfe87909335ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EB35E23E57E9E5C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eb35e23e57e9e5c0(regime);
                    bencher.iter(|| rust_eb35e23e57e9e5c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EB35E23E57E9E5C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eb35e23e57e9e5c0(regime);
                    bencher.iter(|| reference_eb35e23e57e9e5c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AF38FF661B76B912.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_af38ff661b76b912(regime);
                    bencher.iter(|| rust_af38ff661b76b912(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF38FF661B76B912.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af38ff661b76b912(regime);
                    bencher.iter(|| reference_af38ff661b76b912(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_06B38974E118A4C1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_06b38974e118a4c1(regime);
                    bencher.iter(|| rust_06b38974e118a4c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_06B38974E118A4C1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_06b38974e118a4c1(regime);
                    bencher.iter(|| reference_06b38974e118a4c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7D09502FA80948DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7d09502fa80948dd(regime);
                    bencher.iter(|| rust_7d09502fa80948dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7D09502FA80948DD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7d09502fa80948dd(regime);
                    bencher.iter(|| reference_7d09502fa80948dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_64A8446B275D7390.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_64a8446b275d7390(regime);
                    bencher.iter(|| rust_64a8446b275d7390(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_64A8446B275D7390.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_64a8446b275d7390(regime);
                    bencher.iter(|| reference_64a8446b275d7390(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7FDCFE04B70E1E17.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7fdcfe04b70e1e17(regime);
                    bencher.iter(|| rust_7fdcfe04b70e1e17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7FDCFE04B70E1E17.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7fdcfe04b70e1e17(regime);
                    bencher.iter(|| reference_7fdcfe04b70e1e17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2B134F880468D1CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2b134f880468d1ce(regime);
                    bencher.iter(|| rust_2b134f880468d1ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2B134F880468D1CE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2b134f880468d1ce(regime);
                    bencher.iter(|| reference_2b134f880468d1ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6B0D8624CF02F9D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6b0d8624cf02f9d8(regime);
                    bencher.iter(|| rust_6b0d8624cf02f9d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6B0D8624CF02F9D8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6b0d8624cf02f9d8(regime);
                    bencher.iter(|| reference_6b0d8624cf02f9d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1396F750ABC5B8C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1396f750abc5b8c0(regime);
                    bencher.iter(|| rust_1396f750abc5b8c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1396F750ABC5B8C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1396f750abc5b8c0(regime);
                    bencher.iter(|| reference_1396f750abc5b8c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_18778E9082A02125.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_18778e9082a02125(regime);
                    bencher.iter(|| rust_18778e9082a02125(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_18778E9082A02125.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_18778e9082a02125(regime);
                    bencher.iter(|| reference_18778e9082a02125(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3561F18BFF2FF284.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3561f18bff2ff284(regime);
                    bencher.iter(|| rust_3561f18bff2ff284(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3561F18BFF2FF284.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3561f18bff2ff284(regime);
                    bencher.iter(|| reference_3561f18bff2ff284(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5D4833ABBA9D13A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5d4833abba9d13a4(regime);
                    bencher.iter(|| rust_5d4833abba9d13a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5D4833ABBA9D13A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5d4833abba9d13a4(regime);
                    bencher.iter(|| reference_5d4833abba9d13a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A3D1BDC8B001B2C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a3d1bdc8b001b2c9(regime);
                    bencher.iter(|| rust_a3d1bdc8b001b2c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A3D1BDC8B001B2C9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a3d1bdc8b001b2c9(regime);
                    bencher.iter(|| reference_a3d1bdc8b001b2c9(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_5A11ACE275D22F2A , REFERENCE_5A11ACE275D22F2A , NATIVE_715535963B85BC28 , RUST_715535963B85BC28 , REFERENCE_715535963B85BC28 , RUST_19B911539901CC25 , REFERENCE_19B911539901CC25 , RUST_50F7368FA5D8E1E6 , REFERENCE_50F7368FA5D8E1E6 , NATIVE_2E6A71F5F0E60924 , RUST_2E6A71F5F0E60924 , REFERENCE_2E6A71F5F0E60924 , RUST_733861E274B52CA0 , REFERENCE_733861E274B52CA0 , RUST_20E3012D1266FC32 , REFERENCE_20E3012D1266FC32 , RUST_564268D0ECF26FBB , REFERENCE_564268D0ECF26FBB , RUST_6E7D13242626DFF6 , REFERENCE_6E7D13242626DFF6 , RUST_E58B652ED6ED29D2 , REFERENCE_E58B652ED6ED29D2 , RUST_E963BA2A0D3BBA6D , REFERENCE_E963BA2A0D3BBA6D , RUST_FAADA485F13FA6A6 , REFERENCE_FAADA485F13FA6A6 , RUST_7E49647C815B78D9 , REFERENCE_7E49647C815B78D9 , RUST_F8B4BAD5BA522A8B , REFERENCE_F8B4BAD5BA522A8B , RUST_06351C6BB5F1C43B , REFERENCE_06351C6BB5F1C43B , RUST_2926812D5AA2C58C , REFERENCE_2926812D5AA2C58C , RUST_544E83CD1B0631D3 , REFERENCE_544E83CD1B0631D3 , RUST_CC6CD8522F922510 , REFERENCE_CC6CD8522F922510 , RUST_D97CFE87909335EF , REFERENCE_D97CFE87909335EF , RUST_EB35E23E57E9E5C0 , REFERENCE_EB35E23E57E9E5C0 , RUST_AF38FF661B76B912 , REFERENCE_AF38FF661B76B912 , RUST_06B38974E118A4C1 , REFERENCE_06B38974E118A4C1 , RUST_7D09502FA80948DD , REFERENCE_7D09502FA80948DD , RUST_64A8446B275D7390 , REFERENCE_64A8446B275D7390 , RUST_7FDCFE04B70E1E17 , REFERENCE_7FDCFE04B70E1E17 , RUST_2B134F880468D1CE , REFERENCE_2B134F880468D1CE , RUST_6B0D8624CF02F9D8 , REFERENCE_6B0D8624CF02F9D8 , RUST_1396F750ABC5B8C0 , REFERENCE_1396F750ABC5B8C0 , RUST_18778E9082A02125 , REFERENCE_18778E9082A02125 , RUST_3561F18BFF2FF284 , REFERENCE_3561F18BFF2FF284 , RUST_5D4833ABBA9D13A4 , REFERENCE_5D4833ABBA9D13A4 , RUST_A3D1BDC8B001B2C9 , REFERENCE_A3D1BDC8B001B2C9] , } , } ,);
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
