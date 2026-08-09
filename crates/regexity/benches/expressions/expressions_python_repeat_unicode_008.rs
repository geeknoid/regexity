//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_repeat_unicode_008";
regexity::regex!(Native0, "ID_FS_UUID=(.*)\n", dialect = Python);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "ID_FS_UUID=(.*)\n", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\`(\\d*)\\`", dialect = Python);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\`(\\d*)\\`", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "VERSION_ID=\\\"(.*)\\\"", dialect = Python);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "VERSION_ID=\\\"(.*)\\\"", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "DISTRIB_RELEASE=\"(.*)\"", dialect = Python);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "DISTRIB_RELEASE=\"(.*)\"", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "```json\\n(.*)\\n```", dialect = Python);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "```json\\n(.*)\\n```", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "FOUND(.*)ENDFOUND", dialect = Python);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "FOUND(.*)ENDFOUND", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "Landroid/support/v(\\d*)/app/Fragment;",
    dialect = Python
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "Landroid/support/v(\\d*)/app/Fragment;",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "DISTRIB_CODENAME=\"(.*)\"", dialect = Python);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "DISTRIB_CODENAME=\"(.*)\"", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "end-(\\d*)c", dialect = Python);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "end-(\\d*)c", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "<think>(.*)</think>", dialect = Python);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "<think>(.*)</think>", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\(([^()]*)\\)", dialect = Python);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\(([^()]*)\\)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "<url>(.*)</url>", dialect = Python);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "<url>(.*)</url>", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "<([^<>\\n\\\\\\x00]*)>", dialect = Python);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "<([^<>\\n\\\\\\x00]*)>", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "<(/*)(\\w*)>", dialect = Python);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "<(/*)(\\w*)>", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "@\\[(osf)\\]\\(([^)]+)\\)", dialect = Python);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "@\\[(osf)\\]\\(([^)]+)\\)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "coding[:=]\\s*([-\\w.]+)", dialect = Python);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "coding[:=]\\s*([-\\w.]+)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "\\(\\?.+?\\)?\\)", dialect = Python);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "\\(\\?.+?\\)?\\)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "<[^<]+?>", dialect = Python);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "<[^<]+?>", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, ":[a-zA-Z]+:`(.+?)`", dialect = Python);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, ":[a-zA-Z]+:`(.+?)`", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "engine-[0-9]+\\.[0-9]+.*", dialect = Python);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "engine-[0-9]+\\.[0-9]+.*", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "PP SIZE:\\s+(\\d+\\s+\\S+)", dialect = Python);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "PP SIZE:\\s+(\\d+\\s+\\S+)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "permission\\s+([a-z_]+)\\s+is\\s+required",
    dialect = Python
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "permission\\s+([a-z_]+)\\s+is\\s+required",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "must not exceed\\s+(\\d+)", dialect = Python);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "must not exceed\\s+(\\d+)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "-arch\\s+(\\S+)", dialect = Python);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "-arch\\s+(\\S+)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "token\\s+(.+)", dialect = Python);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "token\\s+(.+)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "less than or equal to\\s+(\\d+)",
    dialect = Python
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "less than or equal to\\s+(\\d+)", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "at most\\s+(\\d+)", dialect = Python);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "at most\\s+(\\d+)", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "smaller than or equal to\\s+(\\d+)",
    dialect = Python
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "smaller than or equal to\\s+(\\d+)", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "INFO\\s+(\\d{2})-(\\d{2})\\s+(\\d{2}:\\d{2}:\\d{2})",
    dialect = Python
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "INFO\\s+(\\d{2})-(\\d{2})\\s+(\\d{2}:\\d{2}:\\d{2})",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "#define DT_DRV_COMPAT\\s+(.*)", dialect = Python);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "#define DT_DRV_COMPAT\\s+(.*)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "cp\\d+(.*)", dialect = Python);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "cp\\d+(.*)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "\\.(?:\\s+)", dialect = Python);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "\\.(?:\\s+)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 4898usize,
        id: "1e67b8695ac93606",
        pattern: "ID_FS_UUID=(.*)\n",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/facts/hardware/linux.py#L499",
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
        index: 14912usize,
        id: "207eb9dbd308c34a",
        pattern: "\\`(\\d*)\\`",
        engine: "Python re",
        url: "https://github.com/mathics/Mathics/blob/318e06dea8f1c70758a50cb2f95c9900150e3a68/mathics/core/util.py#L9",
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
        index: 5226usize,
        id: "3f1a3c1017d19aa3",
        pattern: "VERSION_ID=\\\"(.*)\\\"",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/facts/system/distribution.py#L230",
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
        index: 4797usize,
        id: "40526c1e90bfd08e",
        pattern: "DISTRIB_RELEASE=\"(.*)\"",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/facts/system/distribution.py#L254",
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
        index: 14936usize,
        id: "6bdbc4a8ba7e7a62",
        pattern: "```json\\n(.*)\\n```",
        engine: "Python re",
        url: "https://github.com/IPADS-SAI/MobiAgent/blob/4ee794021bb34a8de4d00c52ca8fa6f0065a45ff/collect/auto/server.py#L276",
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
        index: 4836usize,
        id: "768fd41b02e0bd37",
        pattern: "FOUND(.*)ENDFOUND",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/executor/interpreter_discovery.py#L16",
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
        index: 15363usize,
        id: "956c2b5183c01916",
        pattern: "Landroid/support/v(\\d*)/app/Fragment;",
        engine: "Python re",
        url: "https://github.com/gomesrocha/MobiSec/blob/b133221b6450ecd421f1d65588a07441278a0cda/androbugs/androbugs.py#L2440",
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
        index: 4796usize,
        id: "a3f3a87a378c8e25",
        pattern: "DISTRIB_CODENAME=\"(.*)\"",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/facts/system/distribution.py#L257",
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
        index: 13236usize,
        id: "a5d99534f6657153",
        pattern: "end-(\\d*)c",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/idlelib/idle_test/mock_tk.py#L161",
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
        index: 15413usize,
        id: "b50a1520a966395d",
        pattern: "<think>(.*)</think>",
        engine: "Python re",
        url: "https://github.com/uclanlp/OpenVLThinker/blob/3756c0b01917b0cacd1e0c1b75956f4b42d3b56f/v1/train/llama-factory/src/llamafactory/data/formatter.py#L103",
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
        index: 15275usize,
        id: "bb9180646cb99b6e",
        pattern: "\\(([^()]*)\\)",
        engine: "Python re",
        url: "https://github.com/mikeschinkel/endless/blob/924a995afff92a1b7f2a8fc13dd53f4293be6183/tests/test_project_path.py#L350",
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
        index: 4481usize,
        id: "da2e241c0e615b25",
        pattern: "<url>(.*)</url>",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_internal/vcs/subversion.py#L28",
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
        index: 15461usize,
        id: "da7a14ed31ca2ce8",
        pattern: "<([^<>\\n\\\\\\x00]*)>",
        engine: "Python re",
        url: "https://github.com/sunandha2/salary-truth-hyderabad/blob/e33c4faade8f55cb407d9734b939660ab6695b73/venv/Lib/site-packages/mistune/helpers.py#L13",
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
        index: 4243usize,
        id: "4c1b8222634b7361",
        pattern: "<(/*)(\\w*)>",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/cli/chat.py#L142",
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
        index: 14953usize,
        id: "b8d1287ea62a4a0a",
        pattern: "@\\[(osf)\\]\\(([^)]+)\\)",
        engine: "Python re",
        url: "https://github.com/SigProfilerSuite/SigProfilerMatrixGenerator/blob/c790cd11f3e3b652552111048d3202008bf0afc1/mkdocs_hooks.py#L12",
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
        index: 13153usize,
        id: "5aa305ea3921022f",
        pattern: "coding[:=]\\s*([-\\w.]+)",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/utils/openpy.py#L16",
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
        index: 6526usize,
        id: "11516e96a31021c3",
        pattern: "\\(\\?.+?\\)?\\)",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/core_model_loading.py#L725",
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
        index: 4305usize,
        id: "2c7081a584bd349b",
        pattern: "<[^<]+?>",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/search/__init__.py#L242",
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
        index: 15337usize,
        id: "4fe821db8b230655",
        pattern: ":[a-zA-Z]+:`(.+?)`",
        engine: "Python re",
        url: "https://github.com/Snowflake-Labs/coco-skills/blob/de7ae178ee229a82719a829176a59288b5127cfa/skills/spark-migration/snowpark-connect/scripts/assessment/recipe_resolved_panel.py#L71",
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
        index: 14947usize,
        id: "5a04dca96098f3cc",
        pattern: "engine-[0-9]+\\.[0-9]+.*",
        engine: "Python re",
        url: "https://github.com/gem/oq-engine/blob/7220c62e7683d546b64190c0b1abd6dac6e80bec/doc/conf.py#L35",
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
        index: 5064usize,
        id: "92937657b2f980d6",
        pattern: "PP SIZE:\\s+(\\d+\\s+\\S+)",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/facts/hardware/aix.py#L210",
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
        index: 15097usize,
        id: "dcf9a59dbef51826",
        pattern: "permission\\s+([a-z_]+)\\s+is\\s+required",
        engine: "Python re",
        url: "https://github.com/pullboxapp/pullbox/blob/ff42c2283a31cf118339bf8722ce696b642d86d6/src/pullbox/providers/airdcpp/api_client.py#L57",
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
        index: 15322usize,
        id: "08d3b3fdc98aebb1",
        pattern: "must not exceed\\s+(\\d+)",
        engine: "Python re",
        url: "https://github.com/m-faizan-tariq/free-claude-code-enhanced/blob/127d35320bb5d1f7df41548124dde264d73d57bc/src/free_claude_code/providers/openai_chat/output_cap.py#L32",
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
        index: 3387usize,
        id: "2096a3c54beb9647",
        pattern: "-arch\\s+(\\S+)",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/_osx_support.py#L544",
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
        index: 13815usize,
        id: "2c82399856706296",
        pattern: "token\\s+(.+)",
        engine: "Python re",
        url: "https://github.com/jupyter/jupyter_server/blob/14b40e6717b4093628a748fd46ca86570405bc70/jupyter_server/auth/login.py#L163",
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
        index: 15318usize,
        id: "c3035e5aee1ce02f",
        pattern: "less than or equal to\\s+(\\d+)",
        engine: "Python re",
        url: "https://github.com/m-faizan-tariq/free-claude-code-enhanced/blob/127d35320bb5d1f7df41548124dde264d73d57bc/src/free_claude_code/providers/openai_chat/output_cap.py#L28",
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
        index: 15321usize,
        id: "c6aa1e775bcfcfa9",
        pattern: "at most\\s+(\\d+)",
        engine: "Python re",
        url: "https://github.com/m-faizan-tariq/free-claude-code-enhanced/blob/127d35320bb5d1f7df41548124dde264d73d57bc/src/free_claude_code/providers/openai_chat/output_cap.py#L31",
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
        index: 15319usize,
        id: "c9a279271b020ffe",
        pattern: "smaller than or equal to\\s+(\\d+)",
        engine: "Python re",
        url: "https://github.com/m-faizan-tariq/free-claude-code-enhanced/blob/127d35320bb5d1f7df41548124dde264d73d57bc/src/free_claude_code/providers/openai_chat/output_cap.py#L29",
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
        index: 15384usize,
        id: "1e1411f4d45439df",
        pattern: "INFO\\s+(\\d{2})-(\\d{2})\\s+(\\d{2}:\\d{2}:\\d{2})",
        engine: "Python re",
        url: "https://github.com/CirillaQL/Sweep_LLM_Jobs/blob/6226f8ddaa051a1fabd0ccbec30549952a5b416f/jobs/20260827-144306-luqia-xpyd-history-seeded-feedback-ganymede-smoke/source/paper/scripts/figures/analyze_cd_info_to_end_sensitivity.py#L37",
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
        index: 15579usize,
        id: "1e3300487cd5856c",
        pattern: "#define DT_DRV_COMPAT\\s+(.*)",
        engine: "Python re",
        url: "https://github.com/alifsemi/zephyr_alif/blob/260519829a2cafad9ebde2e1061ff2dacb082bc0/doc/_scripts/gen_devicetree_rest.py#L253",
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
        index: 13169usize,
        id: "21cee477086a0378",
        pattern: "cp\\d+(.*)",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/packaging/tags.py#L335",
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
        index: 6598usize,
        id: "855518d76bbfdbbd",
        pattern: "\\.(?:\\s+)",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/ext/autosummary/__init__.py#L105",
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
    fn setup_rust_1e67b8695ac93606(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1E67B8695AC93606,
        GROUP_NAME,
        "count_rust_id_fs_uuid_1e67b8695ac93606"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1e67b8695ac93606)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1e67b8695ac93606)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1e67b8695ac93606)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1e67b8695ac93606)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1e67b8695ac93606)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1e67b8695ac93606)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1e67b8695ac93606)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1e67b8695ac93606)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1e67b8695ac93606)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1e67b8695ac93606)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1e67b8695ac93606)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1e67b8695ac93606)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1e67b8695ac93606)]
    fn rust_1e67b8695ac93606(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1e67b8695ac93606"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1e67b8695ac93606(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1E67B8695AC93606,
        GROUP_NAME,
        "count_rust_id_fs_uuid_1e67b8695ac93606"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1e67b8695ac93606)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1e67b8695ac93606)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1e67b8695ac93606)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1e67b8695ac93606)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1e67b8695ac93606)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1e67b8695ac93606)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1e67b8695ac93606)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1e67b8695ac93606)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1e67b8695ac93606)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1e67b8695ac93606)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1e67b8695ac93606)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1e67b8695ac93606)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1e67b8695ac93606)]
    fn reference_1e67b8695ac93606(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1e67b8695ac93606"
        );
        std::hint::black_box(result)
    }
    fn setup_native_207eb9dbd308c34a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_207EB9DBD308C34A, GROUP_NAME, "count_python_d_207eb9dbd308c34a")]
    #[bench::empty(args = (0usize), setup = setup_native_207eb9dbd308c34a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_207eb9dbd308c34a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_207eb9dbd308c34a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_207eb9dbd308c34a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_207eb9dbd308c34a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_207eb9dbd308c34a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_207eb9dbd308c34a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_207eb9dbd308c34a)]
    #[bench::space_run(args = (8usize), setup = setup_native_207eb9dbd308c34a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_207eb9dbd308c34a)]
    #[bench::alternating(args = (10usize), setup = setup_native_207eb9dbd308c34a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_207eb9dbd308c34a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_207eb9dbd308c34a)]
    fn native_207eb9dbd308c34a(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_207eb9dbd308c34a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_207eb9dbd308c34a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_207EB9DBD308C34A, GROUP_NAME, "count_rust_d_207eb9dbd308c34a")]
    #[bench::empty(args = (0usize), setup = setup_rust_207eb9dbd308c34a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_207eb9dbd308c34a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_207eb9dbd308c34a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_207eb9dbd308c34a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_207eb9dbd308c34a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_207eb9dbd308c34a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_207eb9dbd308c34a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_207eb9dbd308c34a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_207eb9dbd308c34a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_207eb9dbd308c34a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_207eb9dbd308c34a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_207eb9dbd308c34a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_207eb9dbd308c34a)]
    fn rust_207eb9dbd308c34a(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_207eb9dbd308c34a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_207eb9dbd308c34a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_207EB9DBD308C34A,
        GROUP_NAME,
        "count_rust_d_207eb9dbd308c34a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_207eb9dbd308c34a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_207eb9dbd308c34a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_207eb9dbd308c34a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_207eb9dbd308c34a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_207eb9dbd308c34a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_207eb9dbd308c34a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_207eb9dbd308c34a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_207eb9dbd308c34a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_207eb9dbd308c34a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_207eb9dbd308c34a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_207eb9dbd308c34a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_207eb9dbd308c34a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_207eb9dbd308c34a)]
    fn reference_207eb9dbd308c34a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_207eb9dbd308c34a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3f1a3c1017d19aa3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3F1A3C1017D19AA3,
        GROUP_NAME,
        "count_rust_version_id_3f1a3c1017d19aa3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3f1a3c1017d19aa3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3f1a3c1017d19aa3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3f1a3c1017d19aa3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3f1a3c1017d19aa3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3f1a3c1017d19aa3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3f1a3c1017d19aa3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3f1a3c1017d19aa3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3f1a3c1017d19aa3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3f1a3c1017d19aa3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3f1a3c1017d19aa3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3f1a3c1017d19aa3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3f1a3c1017d19aa3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3f1a3c1017d19aa3)]
    fn rust_3f1a3c1017d19aa3(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3f1a3c1017d19aa3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3f1a3c1017d19aa3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3F1A3C1017D19AA3,
        GROUP_NAME,
        "count_rust_version_id_3f1a3c1017d19aa3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3f1a3c1017d19aa3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3f1a3c1017d19aa3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3f1a3c1017d19aa3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3f1a3c1017d19aa3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3f1a3c1017d19aa3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3f1a3c1017d19aa3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3f1a3c1017d19aa3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3f1a3c1017d19aa3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3f1a3c1017d19aa3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3f1a3c1017d19aa3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3f1a3c1017d19aa3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3f1a3c1017d19aa3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3f1a3c1017d19aa3)]
    fn reference_3f1a3c1017d19aa3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3f1a3c1017d19aa3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_40526c1e90bfd08e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_40526C1E90BFD08E,
        GROUP_NAME,
        "count_rust_distrib_release_40526c1e90bfd08e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_40526c1e90bfd08e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_40526c1e90bfd08e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_40526c1e90bfd08e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_40526c1e90bfd08e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_40526c1e90bfd08e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_40526c1e90bfd08e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_40526c1e90bfd08e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_40526c1e90bfd08e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_40526c1e90bfd08e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_40526c1e90bfd08e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_40526c1e90bfd08e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_40526c1e90bfd08e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_40526c1e90bfd08e)]
    fn rust_40526c1e90bfd08e(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_40526c1e90bfd08e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_40526c1e90bfd08e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_40526C1E90BFD08E,
        GROUP_NAME,
        "count_rust_distrib_release_40526c1e90bfd08e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_40526c1e90bfd08e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_40526c1e90bfd08e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_40526c1e90bfd08e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_40526c1e90bfd08e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_40526c1e90bfd08e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_40526c1e90bfd08e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_40526c1e90bfd08e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_40526c1e90bfd08e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_40526c1e90bfd08e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_40526c1e90bfd08e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_40526c1e90bfd08e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_40526c1e90bfd08e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_40526c1e90bfd08e)]
    fn reference_40526c1e90bfd08e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_40526c1e90bfd08e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6bdbc4a8ba7e7a62(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6BDBC4A8BA7E7A62,
        GROUP_NAME,
        "count_rust_json_n_n_6bdbc4a8ba7e7a62"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6bdbc4a8ba7e7a62)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6bdbc4a8ba7e7a62)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6bdbc4a8ba7e7a62)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6bdbc4a8ba7e7a62)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6bdbc4a8ba7e7a62)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6bdbc4a8ba7e7a62)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6bdbc4a8ba7e7a62)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6bdbc4a8ba7e7a62)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6bdbc4a8ba7e7a62)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6bdbc4a8ba7e7a62)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6bdbc4a8ba7e7a62)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6bdbc4a8ba7e7a62)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6bdbc4a8ba7e7a62)]
    fn rust_6bdbc4a8ba7e7a62(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6bdbc4a8ba7e7a62"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6bdbc4a8ba7e7a62(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6BDBC4A8BA7E7A62,
        GROUP_NAME,
        "count_rust_json_n_n_6bdbc4a8ba7e7a62"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6bdbc4a8ba7e7a62)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6bdbc4a8ba7e7a62)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6bdbc4a8ba7e7a62)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6bdbc4a8ba7e7a62)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6bdbc4a8ba7e7a62)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6bdbc4a8ba7e7a62)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6bdbc4a8ba7e7a62)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6bdbc4a8ba7e7a62)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6bdbc4a8ba7e7a62)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6bdbc4a8ba7e7a62)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6bdbc4a8ba7e7a62)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6bdbc4a8ba7e7a62)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6bdbc4a8ba7e7a62)]
    fn reference_6bdbc4a8ba7e7a62(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6bdbc4a8ba7e7a62"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_768fd41b02e0bd37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_768FD41B02E0BD37,
        GROUP_NAME,
        "count_rust_found_endfound_768fd41b02e0bd37"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_768fd41b02e0bd37)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_768fd41b02e0bd37)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_768fd41b02e0bd37)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_768fd41b02e0bd37)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_768fd41b02e0bd37)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_768fd41b02e0bd37)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_768fd41b02e0bd37)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_768fd41b02e0bd37)]
    #[bench::space_run(args = (8usize), setup = setup_rust_768fd41b02e0bd37)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_768fd41b02e0bd37)]
    #[bench::alternating(args = (10usize), setup = setup_rust_768fd41b02e0bd37)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_768fd41b02e0bd37)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_768fd41b02e0bd37)]
    fn rust_768fd41b02e0bd37(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_768fd41b02e0bd37"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_768fd41b02e0bd37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_768FD41B02E0BD37,
        GROUP_NAME,
        "count_rust_found_endfound_768fd41b02e0bd37"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_768fd41b02e0bd37)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_768fd41b02e0bd37)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_768fd41b02e0bd37)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_768fd41b02e0bd37)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_768fd41b02e0bd37)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_768fd41b02e0bd37)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_768fd41b02e0bd37)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_768fd41b02e0bd37)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_768fd41b02e0bd37)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_768fd41b02e0bd37)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_768fd41b02e0bd37)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_768fd41b02e0bd37)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_768fd41b02e0bd37)]
    fn reference_768fd41b02e0bd37(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_768fd41b02e0bd37"
        );
        std::hint::black_box(result)
    }
    fn setup_native_956c2b5183c01916(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_956C2B5183C01916,
        GROUP_NAME,
        "count_python_landroid_support_v_d_956c2b5183c01916"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_956c2b5183c01916)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_956c2b5183c01916)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_956c2b5183c01916)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_956c2b5183c01916)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_956c2b5183c01916)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_956c2b5183c01916)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_956c2b5183c01916)]
    #[bench::zero_run(args = (7usize), setup = setup_native_956c2b5183c01916)]
    #[bench::space_run(args = (8usize), setup = setup_native_956c2b5183c01916)]
    #[bench::newline_run(args = (9usize), setup = setup_native_956c2b5183c01916)]
    #[bench::alternating(args = (10usize), setup = setup_native_956c2b5183c01916)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_956c2b5183c01916)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_956c2b5183c01916)]
    fn native_956c2b5183c01916(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_956c2b5183c01916"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_956c2b5183c01916(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_956C2B5183C01916,
        GROUP_NAME,
        "count_rust_landroid_support_v_d_956c2b5183c01916"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_956c2b5183c01916)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_956c2b5183c01916)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_956c2b5183c01916)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_956c2b5183c01916)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_956c2b5183c01916)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_956c2b5183c01916)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_956c2b5183c01916)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_956c2b5183c01916)]
    #[bench::space_run(args = (8usize), setup = setup_rust_956c2b5183c01916)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_956c2b5183c01916)]
    #[bench::alternating(args = (10usize), setup = setup_rust_956c2b5183c01916)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_956c2b5183c01916)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_956c2b5183c01916)]
    fn rust_956c2b5183c01916(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_956c2b5183c01916"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_956c2b5183c01916(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_956C2B5183C01916,
        GROUP_NAME,
        "count_rust_landroid_support_v_d_956c2b5183c01916"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_956c2b5183c01916)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_956c2b5183c01916)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_956c2b5183c01916)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_956c2b5183c01916)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_956c2b5183c01916)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_956c2b5183c01916)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_956c2b5183c01916)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_956c2b5183c01916)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_956c2b5183c01916)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_956c2b5183c01916)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_956c2b5183c01916)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_956c2b5183c01916)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_956c2b5183c01916)]
    fn reference_956c2b5183c01916(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_956c2b5183c01916"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a3f3a87a378c8e25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A3F3A87A378C8E25,
        GROUP_NAME,
        "count_rust_distrib_codename_a3f3a87a378c8e25"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a3f3a87a378c8e25)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a3f3a87a378c8e25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a3f3a87a378c8e25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a3f3a87a378c8e25)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a3f3a87a378c8e25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a3f3a87a378c8e25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a3f3a87a378c8e25)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a3f3a87a378c8e25)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a3f3a87a378c8e25)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a3f3a87a378c8e25)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a3f3a87a378c8e25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a3f3a87a378c8e25)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a3f3a87a378c8e25)]
    fn rust_a3f3a87a378c8e25(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a3f3a87a378c8e25"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a3f3a87a378c8e25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A3F3A87A378C8E25,
        GROUP_NAME,
        "count_rust_distrib_codename_a3f3a87a378c8e25"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a3f3a87a378c8e25)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a3f3a87a378c8e25)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a3f3a87a378c8e25)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a3f3a87a378c8e25)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a3f3a87a378c8e25)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a3f3a87a378c8e25)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a3f3a87a378c8e25)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a3f3a87a378c8e25)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a3f3a87a378c8e25)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a3f3a87a378c8e25)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a3f3a87a378c8e25)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a3f3a87a378c8e25)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a3f3a87a378c8e25)]
    fn reference_a3f3a87a378c8e25(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a3f3a87a378c8e25"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a5d99534f6657153(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A5D99534F6657153,
        GROUP_NAME,
        "count_rust_end_d_c_a5d99534f6657153"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a5d99534f6657153)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a5d99534f6657153)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a5d99534f6657153)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a5d99534f6657153)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a5d99534f6657153)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a5d99534f6657153)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a5d99534f6657153)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a5d99534f6657153)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a5d99534f6657153)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a5d99534f6657153)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a5d99534f6657153)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a5d99534f6657153)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a5d99534f6657153)]
    fn rust_a5d99534f6657153(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a5d99534f6657153"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a5d99534f6657153(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A5D99534F6657153,
        GROUP_NAME,
        "count_rust_end_d_c_a5d99534f6657153"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a5d99534f6657153)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a5d99534f6657153)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a5d99534f6657153)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a5d99534f6657153)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a5d99534f6657153)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a5d99534f6657153)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a5d99534f6657153)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a5d99534f6657153)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a5d99534f6657153)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a5d99534f6657153)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a5d99534f6657153)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a5d99534f6657153)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a5d99534f6657153)]
    fn reference_a5d99534f6657153(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a5d99534f6657153"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b50a1520a966395d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B50A1520A966395D,
        GROUP_NAME,
        "count_rust_think_think_b50a1520a966395d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b50a1520a966395d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b50a1520a966395d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b50a1520a966395d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b50a1520a966395d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b50a1520a966395d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b50a1520a966395d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b50a1520a966395d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b50a1520a966395d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b50a1520a966395d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b50a1520a966395d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b50a1520a966395d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b50a1520a966395d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b50a1520a966395d)]
    fn rust_b50a1520a966395d(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b50a1520a966395d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b50a1520a966395d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B50A1520A966395D,
        GROUP_NAME,
        "count_rust_think_think_b50a1520a966395d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b50a1520a966395d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b50a1520a966395d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b50a1520a966395d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b50a1520a966395d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b50a1520a966395d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b50a1520a966395d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b50a1520a966395d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b50a1520a966395d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b50a1520a966395d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b50a1520a966395d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b50a1520a966395d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b50a1520a966395d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b50a1520a966395d)]
    fn reference_b50a1520a966395d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b50a1520a966395d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bb9180646cb99b6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BB9180646CB99B6E,
        GROUP_NAME,
        "count_python_pattern_bb9180646cb99b6e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bb9180646cb99b6e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bb9180646cb99b6e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bb9180646cb99b6e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bb9180646cb99b6e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bb9180646cb99b6e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bb9180646cb99b6e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bb9180646cb99b6e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bb9180646cb99b6e)]
    #[bench::space_run(args = (8usize), setup = setup_native_bb9180646cb99b6e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bb9180646cb99b6e)]
    #[bench::alternating(args = (10usize), setup = setup_native_bb9180646cb99b6e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bb9180646cb99b6e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bb9180646cb99b6e)]
    fn native_bb9180646cb99b6e(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bb9180646cb99b6e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bb9180646cb99b6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BB9180646CB99B6E,
        GROUP_NAME,
        "count_rust_pattern_bb9180646cb99b6e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bb9180646cb99b6e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bb9180646cb99b6e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bb9180646cb99b6e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bb9180646cb99b6e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bb9180646cb99b6e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bb9180646cb99b6e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bb9180646cb99b6e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bb9180646cb99b6e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bb9180646cb99b6e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bb9180646cb99b6e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bb9180646cb99b6e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bb9180646cb99b6e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bb9180646cb99b6e)]
    fn rust_bb9180646cb99b6e(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bb9180646cb99b6e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bb9180646cb99b6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BB9180646CB99B6E,
        GROUP_NAME,
        "count_rust_pattern_bb9180646cb99b6e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bb9180646cb99b6e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bb9180646cb99b6e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bb9180646cb99b6e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bb9180646cb99b6e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bb9180646cb99b6e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bb9180646cb99b6e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bb9180646cb99b6e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bb9180646cb99b6e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bb9180646cb99b6e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bb9180646cb99b6e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bb9180646cb99b6e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bb9180646cb99b6e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bb9180646cb99b6e)]
    fn reference_bb9180646cb99b6e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bb9180646cb99b6e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_da2e241c0e615b25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DA2E241C0E615B25,
        GROUP_NAME,
        "count_rust_url_url_da2e241c0e615b25"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_da2e241c0e615b25)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_da2e241c0e615b25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_da2e241c0e615b25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_da2e241c0e615b25)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_da2e241c0e615b25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_da2e241c0e615b25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_da2e241c0e615b25)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_da2e241c0e615b25)]
    #[bench::space_run(args = (8usize), setup = setup_rust_da2e241c0e615b25)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_da2e241c0e615b25)]
    #[bench::alternating(args = (10usize), setup = setup_rust_da2e241c0e615b25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_da2e241c0e615b25)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_da2e241c0e615b25)]
    fn rust_da2e241c0e615b25(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_da2e241c0e615b25"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_da2e241c0e615b25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DA2E241C0E615B25,
        GROUP_NAME,
        "count_rust_url_url_da2e241c0e615b25"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_da2e241c0e615b25)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_da2e241c0e615b25)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_da2e241c0e615b25)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_da2e241c0e615b25)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_da2e241c0e615b25)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_da2e241c0e615b25)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_da2e241c0e615b25)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_da2e241c0e615b25)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_da2e241c0e615b25)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_da2e241c0e615b25)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_da2e241c0e615b25)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_da2e241c0e615b25)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_da2e241c0e615b25)]
    fn reference_da2e241c0e615b25(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_da2e241c0e615b25"
        );
        std::hint::black_box(result)
    }
    fn setup_native_da7a14ed31ca2ce8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DA7A14ED31CA2CE8,
        GROUP_NAME,
        "count_python_n_x00_da7a14ed31ca2ce8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_da7a14ed31ca2ce8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_da7a14ed31ca2ce8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_da7a14ed31ca2ce8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_da7a14ed31ca2ce8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_da7a14ed31ca2ce8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_da7a14ed31ca2ce8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_da7a14ed31ca2ce8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_da7a14ed31ca2ce8)]
    #[bench::space_run(args = (8usize), setup = setup_native_da7a14ed31ca2ce8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_da7a14ed31ca2ce8)]
    #[bench::alternating(args = (10usize), setup = setup_native_da7a14ed31ca2ce8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_da7a14ed31ca2ce8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_da7a14ed31ca2ce8)]
    fn native_da7a14ed31ca2ce8(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_da7a14ed31ca2ce8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_da7a14ed31ca2ce8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DA7A14ED31CA2CE8, GROUP_NAME, "count_rust_n_x00_da7a14ed31ca2ce8")]
    #[bench::empty(args = (0usize), setup = setup_rust_da7a14ed31ca2ce8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_da7a14ed31ca2ce8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_da7a14ed31ca2ce8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_da7a14ed31ca2ce8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_da7a14ed31ca2ce8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_da7a14ed31ca2ce8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_da7a14ed31ca2ce8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_da7a14ed31ca2ce8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_da7a14ed31ca2ce8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_da7a14ed31ca2ce8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_da7a14ed31ca2ce8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_da7a14ed31ca2ce8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_da7a14ed31ca2ce8)]
    fn rust_da7a14ed31ca2ce8(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_da7a14ed31ca2ce8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_da7a14ed31ca2ce8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DA7A14ED31CA2CE8,
        GROUP_NAME,
        "count_rust_n_x00_da7a14ed31ca2ce8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_da7a14ed31ca2ce8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_da7a14ed31ca2ce8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_da7a14ed31ca2ce8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_da7a14ed31ca2ce8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_da7a14ed31ca2ce8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_da7a14ed31ca2ce8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_da7a14ed31ca2ce8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_da7a14ed31ca2ce8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_da7a14ed31ca2ce8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_da7a14ed31ca2ce8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_da7a14ed31ca2ce8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_da7a14ed31ca2ce8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_da7a14ed31ca2ce8)]
    fn reference_da7a14ed31ca2ce8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_da7a14ed31ca2ce8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4c1b8222634b7361(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_4C1B8222634B7361, GROUP_NAME, "count_python_w_4c1b8222634b7361")]
    #[bench::empty(args = (0usize), setup = setup_native_4c1b8222634b7361)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4c1b8222634b7361)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4c1b8222634b7361)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4c1b8222634b7361)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4c1b8222634b7361)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4c1b8222634b7361)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4c1b8222634b7361)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4c1b8222634b7361)]
    #[bench::space_run(args = (8usize), setup = setup_native_4c1b8222634b7361)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4c1b8222634b7361)]
    #[bench::alternating(args = (10usize), setup = setup_native_4c1b8222634b7361)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4c1b8222634b7361)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4c1b8222634b7361)]
    fn native_4c1b8222634b7361(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4c1b8222634b7361"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4c1b8222634b7361(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4C1B8222634B7361, GROUP_NAME, "count_rust_w_4c1b8222634b7361")]
    #[bench::empty(args = (0usize), setup = setup_rust_4c1b8222634b7361)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4c1b8222634b7361)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4c1b8222634b7361)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4c1b8222634b7361)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4c1b8222634b7361)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4c1b8222634b7361)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4c1b8222634b7361)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4c1b8222634b7361)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4c1b8222634b7361)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4c1b8222634b7361)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4c1b8222634b7361)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4c1b8222634b7361)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4c1b8222634b7361)]
    fn rust_4c1b8222634b7361(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4c1b8222634b7361"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4c1b8222634b7361(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4C1B8222634B7361,
        GROUP_NAME,
        "count_rust_w_4c1b8222634b7361"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4c1b8222634b7361)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4c1b8222634b7361)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4c1b8222634b7361)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4c1b8222634b7361)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4c1b8222634b7361)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4c1b8222634b7361)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4c1b8222634b7361)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4c1b8222634b7361)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4c1b8222634b7361)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4c1b8222634b7361)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4c1b8222634b7361)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4c1b8222634b7361)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4c1b8222634b7361)]
    fn reference_4c1b8222634b7361(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4c1b8222634b7361"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b8d1287ea62a4a0a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B8D1287EA62A4A0A, GROUP_NAME, "count_rust_osf_b8d1287ea62a4a0a")]
    #[bench::empty(args = (0usize), setup = setup_rust_b8d1287ea62a4a0a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b8d1287ea62a4a0a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b8d1287ea62a4a0a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b8d1287ea62a4a0a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b8d1287ea62a4a0a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b8d1287ea62a4a0a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b8d1287ea62a4a0a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b8d1287ea62a4a0a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b8d1287ea62a4a0a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b8d1287ea62a4a0a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b8d1287ea62a4a0a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b8d1287ea62a4a0a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b8d1287ea62a4a0a)]
    fn rust_b8d1287ea62a4a0a(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b8d1287ea62a4a0a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b8d1287ea62a4a0a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B8D1287EA62A4A0A,
        GROUP_NAME,
        "count_rust_osf_b8d1287ea62a4a0a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b8d1287ea62a4a0a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b8d1287ea62a4a0a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b8d1287ea62a4a0a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b8d1287ea62a4a0a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b8d1287ea62a4a0a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b8d1287ea62a4a0a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b8d1287ea62a4a0a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b8d1287ea62a4a0a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b8d1287ea62a4a0a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b8d1287ea62a4a0a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b8d1287ea62a4a0a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b8d1287ea62a4a0a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b8d1287ea62a4a0a)]
    fn reference_b8d1287ea62a4a0a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b8d1287ea62a4a0a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5aa305ea3921022f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5AA305EA3921022F,
        GROUP_NAME,
        "count_python_coding_s_w_5aa305ea3921022f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5aa305ea3921022f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5aa305ea3921022f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5aa305ea3921022f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5aa305ea3921022f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5aa305ea3921022f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5aa305ea3921022f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5aa305ea3921022f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5aa305ea3921022f)]
    #[bench::space_run(args = (8usize), setup = setup_native_5aa305ea3921022f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5aa305ea3921022f)]
    #[bench::alternating(args = (10usize), setup = setup_native_5aa305ea3921022f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5aa305ea3921022f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5aa305ea3921022f)]
    fn native_5aa305ea3921022f(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5aa305ea3921022f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5aa305ea3921022f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5AA305EA3921022F,
        GROUP_NAME,
        "count_rust_coding_s_w_5aa305ea3921022f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5aa305ea3921022f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5aa305ea3921022f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5aa305ea3921022f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5aa305ea3921022f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5aa305ea3921022f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5aa305ea3921022f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5aa305ea3921022f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5aa305ea3921022f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5aa305ea3921022f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5aa305ea3921022f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5aa305ea3921022f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5aa305ea3921022f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5aa305ea3921022f)]
    fn rust_5aa305ea3921022f(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5aa305ea3921022f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5aa305ea3921022f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5AA305EA3921022F,
        GROUP_NAME,
        "count_rust_coding_s_w_5aa305ea3921022f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5aa305ea3921022f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5aa305ea3921022f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5aa305ea3921022f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5aa305ea3921022f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5aa305ea3921022f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5aa305ea3921022f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5aa305ea3921022f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5aa305ea3921022f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5aa305ea3921022f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5aa305ea3921022f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5aa305ea3921022f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5aa305ea3921022f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5aa305ea3921022f)]
    fn reference_5aa305ea3921022f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5aa305ea3921022f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_11516e96a31021c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_11516E96A31021C3,
        GROUP_NAME,
        "count_rust_pattern_11516e96a31021c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_11516e96a31021c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_11516e96a31021c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_11516e96a31021c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_11516e96a31021c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_11516e96a31021c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_11516e96a31021c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_11516e96a31021c3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_11516e96a31021c3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_11516e96a31021c3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_11516e96a31021c3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_11516e96a31021c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_11516e96a31021c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_11516e96a31021c3)]
    fn rust_11516e96a31021c3(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_11516e96a31021c3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_11516e96a31021c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_11516E96A31021C3,
        GROUP_NAME,
        "count_rust_pattern_11516e96a31021c3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_11516e96a31021c3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_11516e96a31021c3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_11516e96a31021c3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_11516e96a31021c3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_11516e96a31021c3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_11516e96a31021c3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_11516e96a31021c3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_11516e96a31021c3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_11516e96a31021c3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_11516e96a31021c3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_11516e96a31021c3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_11516e96a31021c3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_11516e96a31021c3)]
    fn reference_11516e96a31021c3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_11516e96a31021c3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2c7081a584bd349b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2C7081A584BD349B,
        GROUP_NAME,
        "count_rust_pattern_2c7081a584bd349b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2c7081a584bd349b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2c7081a584bd349b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2c7081a584bd349b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2c7081a584bd349b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2c7081a584bd349b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2c7081a584bd349b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2c7081a584bd349b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2c7081a584bd349b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2c7081a584bd349b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2c7081a584bd349b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2c7081a584bd349b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2c7081a584bd349b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2c7081a584bd349b)]
    fn rust_2c7081a584bd349b(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2c7081a584bd349b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2c7081a584bd349b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2C7081A584BD349B,
        GROUP_NAME,
        "count_rust_pattern_2c7081a584bd349b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2c7081a584bd349b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2c7081a584bd349b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2c7081a584bd349b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2c7081a584bd349b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2c7081a584bd349b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2c7081a584bd349b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2c7081a584bd349b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2c7081a584bd349b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2c7081a584bd349b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2c7081a584bd349b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2c7081a584bd349b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2c7081a584bd349b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2c7081a584bd349b)]
    fn reference_2c7081a584bd349b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2c7081a584bd349b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4fe821db8b230655(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4FE821DB8B230655,
        GROUP_NAME,
        "count_python_a_za_z_4fe821db8b230655"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4fe821db8b230655)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4fe821db8b230655)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4fe821db8b230655)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4fe821db8b230655)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4fe821db8b230655)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4fe821db8b230655)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4fe821db8b230655)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4fe821db8b230655)]
    #[bench::space_run(args = (8usize), setup = setup_native_4fe821db8b230655)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4fe821db8b230655)]
    #[bench::alternating(args = (10usize), setup = setup_native_4fe821db8b230655)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4fe821db8b230655)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4fe821db8b230655)]
    fn native_4fe821db8b230655(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4fe821db8b230655"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4fe821db8b230655(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4FE821DB8B230655,
        GROUP_NAME,
        "count_rust_a_za_z_4fe821db8b230655"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4fe821db8b230655)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4fe821db8b230655)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4fe821db8b230655)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4fe821db8b230655)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4fe821db8b230655)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4fe821db8b230655)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4fe821db8b230655)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4fe821db8b230655)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4fe821db8b230655)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4fe821db8b230655)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4fe821db8b230655)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4fe821db8b230655)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4fe821db8b230655)]
    fn rust_4fe821db8b230655(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4fe821db8b230655"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4fe821db8b230655(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4FE821DB8B230655,
        GROUP_NAME,
        "count_rust_a_za_z_4fe821db8b230655"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4fe821db8b230655)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4fe821db8b230655)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4fe821db8b230655)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4fe821db8b230655)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4fe821db8b230655)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4fe821db8b230655)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4fe821db8b230655)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4fe821db8b230655)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4fe821db8b230655)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4fe821db8b230655)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4fe821db8b230655)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4fe821db8b230655)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4fe821db8b230655)]
    fn reference_4fe821db8b230655(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4fe821db8b230655"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5a04dca96098f3cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5A04DCA96098F3CC,
        GROUP_NAME,
        "count_rust_engine_0_9_0_5a04dca96098f3cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5a04dca96098f3cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5a04dca96098f3cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5a04dca96098f3cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5a04dca96098f3cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5a04dca96098f3cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5a04dca96098f3cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5a04dca96098f3cc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5a04dca96098f3cc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5a04dca96098f3cc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5a04dca96098f3cc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5a04dca96098f3cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5a04dca96098f3cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5a04dca96098f3cc)]
    fn rust_5a04dca96098f3cc(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5a04dca96098f3cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5a04dca96098f3cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5A04DCA96098F3CC,
        GROUP_NAME,
        "count_rust_engine_0_9_0_5a04dca96098f3cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5a04dca96098f3cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5a04dca96098f3cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5a04dca96098f3cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5a04dca96098f3cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5a04dca96098f3cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5a04dca96098f3cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5a04dca96098f3cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5a04dca96098f3cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5a04dca96098f3cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5a04dca96098f3cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5a04dca96098f3cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5a04dca96098f3cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5a04dca96098f3cc)]
    fn reference_5a04dca96098f3cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5a04dca96098f3cc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_92937657b2f980d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_92937657B2F980D6,
        GROUP_NAME,
        "count_python_pp_size_s_d_92937657b2f980d6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_92937657b2f980d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_92937657b2f980d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_92937657b2f980d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_92937657b2f980d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_92937657b2f980d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_92937657b2f980d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_92937657b2f980d6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_92937657b2f980d6)]
    #[bench::space_run(args = (8usize), setup = setup_native_92937657b2f980d6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_92937657b2f980d6)]
    #[bench::alternating(args = (10usize), setup = setup_native_92937657b2f980d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_92937657b2f980d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_92937657b2f980d6)]
    fn native_92937657b2f980d6(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_92937657b2f980d6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_92937657b2f980d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_92937657B2F980D6,
        GROUP_NAME,
        "count_rust_pp_size_s_d_92937657b2f980d6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_92937657b2f980d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_92937657b2f980d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_92937657b2f980d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_92937657b2f980d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_92937657b2f980d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_92937657b2f980d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_92937657b2f980d6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_92937657b2f980d6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_92937657b2f980d6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_92937657b2f980d6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_92937657b2f980d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_92937657b2f980d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_92937657b2f980d6)]
    fn rust_92937657b2f980d6(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_92937657b2f980d6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_92937657b2f980d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_92937657B2F980D6,
        GROUP_NAME,
        "count_rust_pp_size_s_d_92937657b2f980d6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_92937657b2f980d6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_92937657b2f980d6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_92937657b2f980d6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_92937657b2f980d6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_92937657b2f980d6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_92937657b2f980d6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_92937657b2f980d6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_92937657b2f980d6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_92937657b2f980d6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_92937657b2f980d6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_92937657b2f980d6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_92937657b2f980d6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_92937657b2f980d6)]
    fn reference_92937657b2f980d6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_92937657b2f980d6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dcf9a59dbef51826(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DCF9A59DBEF51826,
        GROUP_NAME,
        "count_python_permission_s_a_z_dcf9a59dbef51826"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dcf9a59dbef51826)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dcf9a59dbef51826)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dcf9a59dbef51826)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dcf9a59dbef51826)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dcf9a59dbef51826)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dcf9a59dbef51826)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dcf9a59dbef51826)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dcf9a59dbef51826)]
    #[bench::space_run(args = (8usize), setup = setup_native_dcf9a59dbef51826)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dcf9a59dbef51826)]
    #[bench::alternating(args = (10usize), setup = setup_native_dcf9a59dbef51826)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dcf9a59dbef51826)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dcf9a59dbef51826)]
    fn native_dcf9a59dbef51826(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dcf9a59dbef51826"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dcf9a59dbef51826(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DCF9A59DBEF51826,
        GROUP_NAME,
        "count_rust_permission_s_a_z_dcf9a59dbef51826"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dcf9a59dbef51826)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dcf9a59dbef51826)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dcf9a59dbef51826)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dcf9a59dbef51826)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dcf9a59dbef51826)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dcf9a59dbef51826)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dcf9a59dbef51826)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dcf9a59dbef51826)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dcf9a59dbef51826)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dcf9a59dbef51826)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dcf9a59dbef51826)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dcf9a59dbef51826)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dcf9a59dbef51826)]
    fn rust_dcf9a59dbef51826(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dcf9a59dbef51826"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dcf9a59dbef51826(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DCF9A59DBEF51826,
        GROUP_NAME,
        "count_rust_permission_s_a_z_dcf9a59dbef51826"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dcf9a59dbef51826)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dcf9a59dbef51826)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dcf9a59dbef51826)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dcf9a59dbef51826)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dcf9a59dbef51826)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dcf9a59dbef51826)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dcf9a59dbef51826)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dcf9a59dbef51826)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dcf9a59dbef51826)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dcf9a59dbef51826)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dcf9a59dbef51826)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dcf9a59dbef51826)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dcf9a59dbef51826)]
    fn reference_dcf9a59dbef51826(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dcf9a59dbef51826"
        );
        std::hint::black_box(result)
    }
    fn setup_native_08d3b3fdc98aebb1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_08D3B3FDC98AEBB1,
        GROUP_NAME,
        "count_python_must_not_exceed_s_08d3b3fdc98aebb1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_08d3b3fdc98aebb1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_08d3b3fdc98aebb1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_08d3b3fdc98aebb1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_08d3b3fdc98aebb1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_08d3b3fdc98aebb1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_08d3b3fdc98aebb1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_08d3b3fdc98aebb1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_08d3b3fdc98aebb1)]
    #[bench::space_run(args = (8usize), setup = setup_native_08d3b3fdc98aebb1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_08d3b3fdc98aebb1)]
    #[bench::alternating(args = (10usize), setup = setup_native_08d3b3fdc98aebb1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_08d3b3fdc98aebb1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_08d3b3fdc98aebb1)]
    fn native_08d3b3fdc98aebb1(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_08d3b3fdc98aebb1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_08d3b3fdc98aebb1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_08D3B3FDC98AEBB1,
        GROUP_NAME,
        "count_rust_must_not_exceed_s_08d3b3fdc98aebb1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_08d3b3fdc98aebb1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_08d3b3fdc98aebb1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_08d3b3fdc98aebb1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_08d3b3fdc98aebb1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_08d3b3fdc98aebb1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_08d3b3fdc98aebb1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_08d3b3fdc98aebb1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_08d3b3fdc98aebb1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_08d3b3fdc98aebb1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_08d3b3fdc98aebb1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_08d3b3fdc98aebb1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_08d3b3fdc98aebb1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_08d3b3fdc98aebb1)]
    fn rust_08d3b3fdc98aebb1(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_08d3b3fdc98aebb1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_08d3b3fdc98aebb1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_08D3B3FDC98AEBB1,
        GROUP_NAME,
        "count_rust_must_not_exceed_s_08d3b3fdc98aebb1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_08d3b3fdc98aebb1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_08d3b3fdc98aebb1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_08d3b3fdc98aebb1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_08d3b3fdc98aebb1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_08d3b3fdc98aebb1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_08d3b3fdc98aebb1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_08d3b3fdc98aebb1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_08d3b3fdc98aebb1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_08d3b3fdc98aebb1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_08d3b3fdc98aebb1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_08d3b3fdc98aebb1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_08d3b3fdc98aebb1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_08d3b3fdc98aebb1)]
    fn reference_08d3b3fdc98aebb1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_08d3b3fdc98aebb1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2096a3c54beb9647(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2096A3C54BEB9647,
        GROUP_NAME,
        "count_python_arch_s_s_2096a3c54beb9647"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2096a3c54beb9647)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2096a3c54beb9647)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2096a3c54beb9647)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2096a3c54beb9647)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2096a3c54beb9647)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2096a3c54beb9647)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2096a3c54beb9647)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2096a3c54beb9647)]
    #[bench::space_run(args = (8usize), setup = setup_native_2096a3c54beb9647)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2096a3c54beb9647)]
    #[bench::alternating(args = (10usize), setup = setup_native_2096a3c54beb9647)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2096a3c54beb9647)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2096a3c54beb9647)]
    fn native_2096a3c54beb9647(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2096a3c54beb9647"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2096a3c54beb9647(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2096A3C54BEB9647,
        GROUP_NAME,
        "count_rust_arch_s_s_2096a3c54beb9647"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2096a3c54beb9647)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2096a3c54beb9647)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2096a3c54beb9647)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2096a3c54beb9647)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2096a3c54beb9647)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2096a3c54beb9647)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2096a3c54beb9647)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2096a3c54beb9647)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2096a3c54beb9647)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2096a3c54beb9647)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2096a3c54beb9647)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2096a3c54beb9647)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2096a3c54beb9647)]
    fn rust_2096a3c54beb9647(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2096a3c54beb9647"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2096a3c54beb9647(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2096A3C54BEB9647,
        GROUP_NAME,
        "count_rust_arch_s_s_2096a3c54beb9647"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2096a3c54beb9647)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2096a3c54beb9647)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2096a3c54beb9647)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2096a3c54beb9647)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2096a3c54beb9647)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2096a3c54beb9647)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2096a3c54beb9647)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2096a3c54beb9647)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2096a3c54beb9647)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2096a3c54beb9647)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2096a3c54beb9647)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2096a3c54beb9647)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2096a3c54beb9647)]
    fn reference_2096a3c54beb9647(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2096a3c54beb9647"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2c82399856706296(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2C82399856706296,
        GROUP_NAME,
        "count_python_token_s_2c82399856706296"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2c82399856706296)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2c82399856706296)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2c82399856706296)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2c82399856706296)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2c82399856706296)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2c82399856706296)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2c82399856706296)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2c82399856706296)]
    #[bench::space_run(args = (8usize), setup = setup_native_2c82399856706296)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2c82399856706296)]
    #[bench::alternating(args = (10usize), setup = setup_native_2c82399856706296)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2c82399856706296)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2c82399856706296)]
    fn native_2c82399856706296(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2c82399856706296"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2c82399856706296(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2C82399856706296,
        GROUP_NAME,
        "count_rust_token_s_2c82399856706296"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2c82399856706296)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2c82399856706296)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2c82399856706296)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2c82399856706296)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2c82399856706296)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2c82399856706296)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2c82399856706296)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2c82399856706296)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2c82399856706296)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2c82399856706296)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2c82399856706296)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2c82399856706296)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2c82399856706296)]
    fn rust_2c82399856706296(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2c82399856706296"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2c82399856706296(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2C82399856706296,
        GROUP_NAME,
        "count_rust_token_s_2c82399856706296"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2c82399856706296)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2c82399856706296)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2c82399856706296)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2c82399856706296)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2c82399856706296)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2c82399856706296)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2c82399856706296)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2c82399856706296)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2c82399856706296)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2c82399856706296)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2c82399856706296)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2c82399856706296)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2c82399856706296)]
    fn reference_2c82399856706296(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2c82399856706296"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c3035e5aee1ce02f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C3035E5AEE1CE02F,
        GROUP_NAME,
        "count_python_less_than_or_equal_c3035e5aee1ce02f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c3035e5aee1ce02f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c3035e5aee1ce02f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c3035e5aee1ce02f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c3035e5aee1ce02f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c3035e5aee1ce02f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c3035e5aee1ce02f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c3035e5aee1ce02f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c3035e5aee1ce02f)]
    #[bench::space_run(args = (8usize), setup = setup_native_c3035e5aee1ce02f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c3035e5aee1ce02f)]
    #[bench::alternating(args = (10usize), setup = setup_native_c3035e5aee1ce02f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c3035e5aee1ce02f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c3035e5aee1ce02f)]
    fn native_c3035e5aee1ce02f(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c3035e5aee1ce02f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c3035e5aee1ce02f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C3035E5AEE1CE02F,
        GROUP_NAME,
        "count_rust_less_than_or_equal_c3035e5aee1ce02f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c3035e5aee1ce02f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c3035e5aee1ce02f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c3035e5aee1ce02f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c3035e5aee1ce02f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c3035e5aee1ce02f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c3035e5aee1ce02f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c3035e5aee1ce02f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c3035e5aee1ce02f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c3035e5aee1ce02f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c3035e5aee1ce02f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c3035e5aee1ce02f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c3035e5aee1ce02f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c3035e5aee1ce02f)]
    fn rust_c3035e5aee1ce02f(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c3035e5aee1ce02f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c3035e5aee1ce02f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C3035E5AEE1CE02F,
        GROUP_NAME,
        "count_rust_less_than_or_equal_c3035e5aee1ce02f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c3035e5aee1ce02f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c3035e5aee1ce02f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c3035e5aee1ce02f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c3035e5aee1ce02f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c3035e5aee1ce02f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c3035e5aee1ce02f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c3035e5aee1ce02f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c3035e5aee1ce02f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c3035e5aee1ce02f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c3035e5aee1ce02f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c3035e5aee1ce02f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c3035e5aee1ce02f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c3035e5aee1ce02f)]
    fn reference_c3035e5aee1ce02f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c3035e5aee1ce02f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c6aa1e775bcfcfa9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C6AA1E775BCFCFA9,
        GROUP_NAME,
        "count_python_at_most_s_d_c6aa1e775bcfcfa9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c6aa1e775bcfcfa9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c6aa1e775bcfcfa9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c6aa1e775bcfcfa9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c6aa1e775bcfcfa9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c6aa1e775bcfcfa9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c6aa1e775bcfcfa9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c6aa1e775bcfcfa9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c6aa1e775bcfcfa9)]
    #[bench::space_run(args = (8usize), setup = setup_native_c6aa1e775bcfcfa9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c6aa1e775bcfcfa9)]
    #[bench::alternating(args = (10usize), setup = setup_native_c6aa1e775bcfcfa9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c6aa1e775bcfcfa9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c6aa1e775bcfcfa9)]
    fn native_c6aa1e775bcfcfa9(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c6aa1e775bcfcfa9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c6aa1e775bcfcfa9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C6AA1E775BCFCFA9,
        GROUP_NAME,
        "count_rust_at_most_s_d_c6aa1e775bcfcfa9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c6aa1e775bcfcfa9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c6aa1e775bcfcfa9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c6aa1e775bcfcfa9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c6aa1e775bcfcfa9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c6aa1e775bcfcfa9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c6aa1e775bcfcfa9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c6aa1e775bcfcfa9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c6aa1e775bcfcfa9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c6aa1e775bcfcfa9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c6aa1e775bcfcfa9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c6aa1e775bcfcfa9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c6aa1e775bcfcfa9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c6aa1e775bcfcfa9)]
    fn rust_c6aa1e775bcfcfa9(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c6aa1e775bcfcfa9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c6aa1e775bcfcfa9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C6AA1E775BCFCFA9,
        GROUP_NAME,
        "count_rust_at_most_s_d_c6aa1e775bcfcfa9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c6aa1e775bcfcfa9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c6aa1e775bcfcfa9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c6aa1e775bcfcfa9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c6aa1e775bcfcfa9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c6aa1e775bcfcfa9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c6aa1e775bcfcfa9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c6aa1e775bcfcfa9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c6aa1e775bcfcfa9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c6aa1e775bcfcfa9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c6aa1e775bcfcfa9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c6aa1e775bcfcfa9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c6aa1e775bcfcfa9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c6aa1e775bcfcfa9)]
    fn reference_c6aa1e775bcfcfa9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c6aa1e775bcfcfa9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c9a279271b020ffe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C9A279271B020FFE,
        GROUP_NAME,
        "count_python_smaller_than_or_equal_c9a279271b020ffe"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c9a279271b020ffe)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c9a279271b020ffe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c9a279271b020ffe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c9a279271b020ffe)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c9a279271b020ffe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c9a279271b020ffe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c9a279271b020ffe)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c9a279271b020ffe)]
    #[bench::space_run(args = (8usize), setup = setup_native_c9a279271b020ffe)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c9a279271b020ffe)]
    #[bench::alternating(args = (10usize), setup = setup_native_c9a279271b020ffe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c9a279271b020ffe)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c9a279271b020ffe)]
    fn native_c9a279271b020ffe(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c9a279271b020ffe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c9a279271b020ffe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C9A279271B020FFE,
        GROUP_NAME,
        "count_rust_smaller_than_or_equal_c9a279271b020ffe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c9a279271b020ffe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c9a279271b020ffe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c9a279271b020ffe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c9a279271b020ffe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c9a279271b020ffe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c9a279271b020ffe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c9a279271b020ffe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c9a279271b020ffe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c9a279271b020ffe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c9a279271b020ffe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c9a279271b020ffe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c9a279271b020ffe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c9a279271b020ffe)]
    fn rust_c9a279271b020ffe(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c9a279271b020ffe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c9a279271b020ffe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C9A279271B020FFE,
        GROUP_NAME,
        "count_rust_smaller_than_or_equal_c9a279271b020ffe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c9a279271b020ffe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c9a279271b020ffe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c9a279271b020ffe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c9a279271b020ffe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c9a279271b020ffe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c9a279271b020ffe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c9a279271b020ffe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c9a279271b020ffe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c9a279271b020ffe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c9a279271b020ffe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c9a279271b020ffe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c9a279271b020ffe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c9a279271b020ffe)]
    fn reference_c9a279271b020ffe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c9a279271b020ffe"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1e1411f4d45439df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1E1411F4D45439DF,
        GROUP_NAME,
        "count_python_info_s_d_2_1e1411f4d45439df"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1e1411f4d45439df)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1e1411f4d45439df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1e1411f4d45439df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1e1411f4d45439df)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1e1411f4d45439df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1e1411f4d45439df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1e1411f4d45439df)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1e1411f4d45439df)]
    #[bench::space_run(args = (8usize), setup = setup_native_1e1411f4d45439df)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1e1411f4d45439df)]
    #[bench::alternating(args = (10usize), setup = setup_native_1e1411f4d45439df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1e1411f4d45439df)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1e1411f4d45439df)]
    fn native_1e1411f4d45439df(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1e1411f4d45439df"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1e1411f4d45439df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1E1411F4D45439DF,
        GROUP_NAME,
        "count_rust_info_s_d_2_1e1411f4d45439df"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1e1411f4d45439df)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1e1411f4d45439df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1e1411f4d45439df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1e1411f4d45439df)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1e1411f4d45439df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1e1411f4d45439df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1e1411f4d45439df)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1e1411f4d45439df)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1e1411f4d45439df)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1e1411f4d45439df)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1e1411f4d45439df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1e1411f4d45439df)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1e1411f4d45439df)]
    fn rust_1e1411f4d45439df(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1e1411f4d45439df"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1e1411f4d45439df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1E1411F4D45439DF,
        GROUP_NAME,
        "count_rust_info_s_d_2_1e1411f4d45439df"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1e1411f4d45439df)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1e1411f4d45439df)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1e1411f4d45439df)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1e1411f4d45439df)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1e1411f4d45439df)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1e1411f4d45439df)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1e1411f4d45439df)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1e1411f4d45439df)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1e1411f4d45439df)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1e1411f4d45439df)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1e1411f4d45439df)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1e1411f4d45439df)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1e1411f4d45439df)]
    fn reference_1e1411f4d45439df(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1e1411f4d45439df"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1e3300487cd5856c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1E3300487CD5856C,
        GROUP_NAME,
        "count_python_define_dt_drv_compat_1e3300487cd5856c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1e3300487cd5856c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1e3300487cd5856c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1e3300487cd5856c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1e3300487cd5856c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1e3300487cd5856c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1e3300487cd5856c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1e3300487cd5856c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1e3300487cd5856c)]
    #[bench::space_run(args = (8usize), setup = setup_native_1e3300487cd5856c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1e3300487cd5856c)]
    #[bench::alternating(args = (10usize), setup = setup_native_1e3300487cd5856c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1e3300487cd5856c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1e3300487cd5856c)]
    fn native_1e3300487cd5856c(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1e3300487cd5856c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1e3300487cd5856c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1E3300487CD5856C,
        GROUP_NAME,
        "count_rust_define_dt_drv_compat_1e3300487cd5856c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1e3300487cd5856c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1e3300487cd5856c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1e3300487cd5856c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1e3300487cd5856c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1e3300487cd5856c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1e3300487cd5856c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1e3300487cd5856c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1e3300487cd5856c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1e3300487cd5856c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1e3300487cd5856c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1e3300487cd5856c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1e3300487cd5856c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1e3300487cd5856c)]
    fn rust_1e3300487cd5856c(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1e3300487cd5856c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1e3300487cd5856c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1E3300487CD5856C,
        GROUP_NAME,
        "count_rust_define_dt_drv_compat_1e3300487cd5856c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1e3300487cd5856c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1e3300487cd5856c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1e3300487cd5856c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1e3300487cd5856c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1e3300487cd5856c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1e3300487cd5856c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1e3300487cd5856c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1e3300487cd5856c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1e3300487cd5856c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1e3300487cd5856c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1e3300487cd5856c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1e3300487cd5856c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1e3300487cd5856c)]
    fn reference_1e3300487cd5856c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1e3300487cd5856c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_21cee477086a0378(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_21CEE477086A0378,
        GROUP_NAME,
        "count_python_cp_d_21cee477086a0378"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_21cee477086a0378)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_21cee477086a0378)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_21cee477086a0378)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_21cee477086a0378)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_21cee477086a0378)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_21cee477086a0378)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_21cee477086a0378)]
    #[bench::zero_run(args = (7usize), setup = setup_native_21cee477086a0378)]
    #[bench::space_run(args = (8usize), setup = setup_native_21cee477086a0378)]
    #[bench::newline_run(args = (9usize), setup = setup_native_21cee477086a0378)]
    #[bench::alternating(args = (10usize), setup = setup_native_21cee477086a0378)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_21cee477086a0378)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_21cee477086a0378)]
    fn native_21cee477086a0378(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_21cee477086a0378"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_21cee477086a0378(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_21CEE477086A0378, GROUP_NAME, "count_rust_cp_d_21cee477086a0378")]
    #[bench::empty(args = (0usize), setup = setup_rust_21cee477086a0378)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_21cee477086a0378)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_21cee477086a0378)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_21cee477086a0378)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_21cee477086a0378)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_21cee477086a0378)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_21cee477086a0378)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_21cee477086a0378)]
    #[bench::space_run(args = (8usize), setup = setup_rust_21cee477086a0378)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_21cee477086a0378)]
    #[bench::alternating(args = (10usize), setup = setup_rust_21cee477086a0378)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_21cee477086a0378)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_21cee477086a0378)]
    fn rust_21cee477086a0378(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_21cee477086a0378"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_21cee477086a0378(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_21CEE477086A0378,
        GROUP_NAME,
        "count_rust_cp_d_21cee477086a0378"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_21cee477086a0378)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_21cee477086a0378)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_21cee477086a0378)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_21cee477086a0378)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_21cee477086a0378)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_21cee477086a0378)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_21cee477086a0378)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_21cee477086a0378)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_21cee477086a0378)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_21cee477086a0378)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_21cee477086a0378)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_21cee477086a0378)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_21cee477086a0378)]
    fn reference_21cee477086a0378(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_21cee477086a0378"
        );
        std::hint::black_box(result)
    }
    fn setup_native_855518d76bbfdbbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_855518D76BBFDBBD, GROUP_NAME, "count_python_s_855518d76bbfdbbd")]
    #[bench::empty(args = (0usize), setup = setup_native_855518d76bbfdbbd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_855518d76bbfdbbd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_855518d76bbfdbbd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_855518d76bbfdbbd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_855518d76bbfdbbd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_855518d76bbfdbbd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_855518d76bbfdbbd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_855518d76bbfdbbd)]
    #[bench::space_run(args = (8usize), setup = setup_native_855518d76bbfdbbd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_855518d76bbfdbbd)]
    #[bench::alternating(args = (10usize), setup = setup_native_855518d76bbfdbbd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_855518d76bbfdbbd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_855518d76bbfdbbd)]
    fn native_855518d76bbfdbbd(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_855518d76bbfdbbd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_855518d76bbfdbbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_855518D76BBFDBBD, GROUP_NAME, "count_rust_s_855518d76bbfdbbd")]
    #[bench::empty(args = (0usize), setup = setup_rust_855518d76bbfdbbd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_855518d76bbfdbbd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_855518d76bbfdbbd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_855518d76bbfdbbd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_855518d76bbfdbbd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_855518d76bbfdbbd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_855518d76bbfdbbd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_855518d76bbfdbbd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_855518d76bbfdbbd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_855518d76bbfdbbd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_855518d76bbfdbbd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_855518d76bbfdbbd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_855518d76bbfdbbd)]
    fn rust_855518d76bbfdbbd(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_855518d76bbfdbbd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_855518d76bbfdbbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_855518D76BBFDBBD,
        GROUP_NAME,
        "count_rust_s_855518d76bbfdbbd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_855518d76bbfdbbd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_855518d76bbfdbbd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_855518d76bbfdbbd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_855518d76bbfdbbd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_855518d76bbfdbbd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_855518d76bbfdbbd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_855518d76bbfdbbd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_855518d76bbfdbbd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_855518d76bbfdbbd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_855518d76bbfdbbd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_855518d76bbfdbbd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_855518d76bbfdbbd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_855518d76bbfdbbd)]
    fn reference_855518d76bbfdbbd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_855518d76bbfdbbd"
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
                criterion::BenchmarkId::new(RUST_1E67B8695AC93606.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1e67b8695ac93606(regime);
                    bencher.iter(|| rust_1e67b8695ac93606(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1E67B8695AC93606.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1e67b8695ac93606(regime);
                    bencher.iter(|| reference_1e67b8695ac93606(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_207EB9DBD308C34A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_207eb9dbd308c34a(regime);
                    bencher.iter(|| native_207eb9dbd308c34a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_207EB9DBD308C34A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_207eb9dbd308c34a(regime);
                    bencher.iter(|| rust_207eb9dbd308c34a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_207EB9DBD308C34A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_207eb9dbd308c34a(regime);
                    bencher.iter(|| reference_207eb9dbd308c34a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3F1A3C1017D19AA3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3f1a3c1017d19aa3(regime);
                    bencher.iter(|| rust_3f1a3c1017d19aa3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3F1A3C1017D19AA3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3f1a3c1017d19aa3(regime);
                    bencher.iter(|| reference_3f1a3c1017d19aa3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_40526C1E90BFD08E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_40526c1e90bfd08e(regime);
                    bencher.iter(|| rust_40526c1e90bfd08e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_40526C1E90BFD08E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_40526c1e90bfd08e(regime);
                    bencher.iter(|| reference_40526c1e90bfd08e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6BDBC4A8BA7E7A62.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6bdbc4a8ba7e7a62(regime);
                    bencher.iter(|| rust_6bdbc4a8ba7e7a62(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6BDBC4A8BA7E7A62.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6bdbc4a8ba7e7a62(regime);
                    bencher.iter(|| reference_6bdbc4a8ba7e7a62(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_768FD41B02E0BD37.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_768fd41b02e0bd37(regime);
                    bencher.iter(|| rust_768fd41b02e0bd37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_768FD41B02E0BD37.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_768fd41b02e0bd37(regime);
                    bencher.iter(|| reference_768fd41b02e0bd37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_956C2B5183C01916.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_956c2b5183c01916(regime);
                    bencher.iter(|| native_956c2b5183c01916(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_956C2B5183C01916.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_956c2b5183c01916(regime);
                    bencher.iter(|| rust_956c2b5183c01916(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_956C2B5183C01916.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_956c2b5183c01916(regime);
                    bencher.iter(|| reference_956c2b5183c01916(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A3F3A87A378C8E25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a3f3a87a378c8e25(regime);
                    bencher.iter(|| rust_a3f3a87a378c8e25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A3F3A87A378C8E25.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a3f3a87a378c8e25(regime);
                    bencher.iter(|| reference_a3f3a87a378c8e25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A5D99534F6657153.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a5d99534f6657153(regime);
                    bencher.iter(|| rust_a5d99534f6657153(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A5D99534F6657153.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a5d99534f6657153(regime);
                    bencher.iter(|| reference_a5d99534f6657153(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B50A1520A966395D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b50a1520a966395d(regime);
                    bencher.iter(|| rust_b50a1520a966395d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B50A1520A966395D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b50a1520a966395d(regime);
                    bencher.iter(|| reference_b50a1520a966395d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BB9180646CB99B6E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bb9180646cb99b6e(regime);
                    bencher.iter(|| native_bb9180646cb99b6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BB9180646CB99B6E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bb9180646cb99b6e(regime);
                    bencher.iter(|| rust_bb9180646cb99b6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BB9180646CB99B6E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bb9180646cb99b6e(regime);
                    bencher.iter(|| reference_bb9180646cb99b6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DA2E241C0E615B25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_da2e241c0e615b25(regime);
                    bencher.iter(|| rust_da2e241c0e615b25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DA2E241C0E615B25.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_da2e241c0e615b25(regime);
                    bencher.iter(|| reference_da2e241c0e615b25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DA7A14ED31CA2CE8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_da7a14ed31ca2ce8(regime);
                    bencher.iter(|| native_da7a14ed31ca2ce8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DA7A14ED31CA2CE8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_da7a14ed31ca2ce8(regime);
                    bencher.iter(|| rust_da7a14ed31ca2ce8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DA7A14ED31CA2CE8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_da7a14ed31ca2ce8(regime);
                    bencher.iter(|| reference_da7a14ed31ca2ce8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4C1B8222634B7361.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4c1b8222634b7361(regime);
                    bencher.iter(|| native_4c1b8222634b7361(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4C1B8222634B7361.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4c1b8222634b7361(regime);
                    bencher.iter(|| rust_4c1b8222634b7361(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4C1B8222634B7361.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4c1b8222634b7361(regime);
                    bencher.iter(|| reference_4c1b8222634b7361(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B8D1287EA62A4A0A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b8d1287ea62a4a0a(regime);
                    bencher.iter(|| rust_b8d1287ea62a4a0a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B8D1287EA62A4A0A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b8d1287ea62a4a0a(regime);
                    bencher.iter(|| reference_b8d1287ea62a4a0a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5AA305EA3921022F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5aa305ea3921022f(regime);
                    bencher.iter(|| native_5aa305ea3921022f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5AA305EA3921022F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5aa305ea3921022f(regime);
                    bencher.iter(|| rust_5aa305ea3921022f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5AA305EA3921022F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5aa305ea3921022f(regime);
                    bencher.iter(|| reference_5aa305ea3921022f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_11516E96A31021C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_11516e96a31021c3(regime);
                    bencher.iter(|| rust_11516e96a31021c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_11516E96A31021C3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_11516e96a31021c3(regime);
                    bencher.iter(|| reference_11516e96a31021c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2C7081A584BD349B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2c7081a584bd349b(regime);
                    bencher.iter(|| rust_2c7081a584bd349b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2C7081A584BD349B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2c7081a584bd349b(regime);
                    bencher.iter(|| reference_2c7081a584bd349b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4FE821DB8B230655.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4fe821db8b230655(regime);
                    bencher.iter(|| native_4fe821db8b230655(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4FE821DB8B230655.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4fe821db8b230655(regime);
                    bencher.iter(|| rust_4fe821db8b230655(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4FE821DB8B230655.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4fe821db8b230655(regime);
                    bencher.iter(|| reference_4fe821db8b230655(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5A04DCA96098F3CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5a04dca96098f3cc(regime);
                    bencher.iter(|| rust_5a04dca96098f3cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5A04DCA96098F3CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5a04dca96098f3cc(regime);
                    bencher.iter(|| reference_5a04dca96098f3cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_92937657B2F980D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_92937657b2f980d6(regime);
                    bencher.iter(|| native_92937657b2f980d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_92937657B2F980D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_92937657b2f980d6(regime);
                    bencher.iter(|| rust_92937657b2f980d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_92937657B2F980D6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_92937657b2f980d6(regime);
                    bencher.iter(|| reference_92937657b2f980d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DCF9A59DBEF51826.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dcf9a59dbef51826(regime);
                    bencher.iter(|| native_dcf9a59dbef51826(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DCF9A59DBEF51826.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dcf9a59dbef51826(regime);
                    bencher.iter(|| rust_dcf9a59dbef51826(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DCF9A59DBEF51826.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dcf9a59dbef51826(regime);
                    bencher.iter(|| reference_dcf9a59dbef51826(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_08D3B3FDC98AEBB1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_08d3b3fdc98aebb1(regime);
                    bencher.iter(|| native_08d3b3fdc98aebb1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_08D3B3FDC98AEBB1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_08d3b3fdc98aebb1(regime);
                    bencher.iter(|| rust_08d3b3fdc98aebb1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_08D3B3FDC98AEBB1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_08d3b3fdc98aebb1(regime);
                    bencher.iter(|| reference_08d3b3fdc98aebb1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2096A3C54BEB9647.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2096a3c54beb9647(regime);
                    bencher.iter(|| native_2096a3c54beb9647(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2096A3C54BEB9647.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2096a3c54beb9647(regime);
                    bencher.iter(|| rust_2096a3c54beb9647(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2096A3C54BEB9647.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2096a3c54beb9647(regime);
                    bencher.iter(|| reference_2096a3c54beb9647(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2C82399856706296.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2c82399856706296(regime);
                    bencher.iter(|| native_2c82399856706296(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2C82399856706296.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2c82399856706296(regime);
                    bencher.iter(|| rust_2c82399856706296(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2C82399856706296.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2c82399856706296(regime);
                    bencher.iter(|| reference_2c82399856706296(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C3035E5AEE1CE02F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c3035e5aee1ce02f(regime);
                    bencher.iter(|| native_c3035e5aee1ce02f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C3035E5AEE1CE02F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c3035e5aee1ce02f(regime);
                    bencher.iter(|| rust_c3035e5aee1ce02f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C3035E5AEE1CE02F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c3035e5aee1ce02f(regime);
                    bencher.iter(|| reference_c3035e5aee1ce02f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C6AA1E775BCFCFA9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c6aa1e775bcfcfa9(regime);
                    bencher.iter(|| native_c6aa1e775bcfcfa9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C6AA1E775BCFCFA9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c6aa1e775bcfcfa9(regime);
                    bencher.iter(|| rust_c6aa1e775bcfcfa9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C6AA1E775BCFCFA9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c6aa1e775bcfcfa9(regime);
                    bencher.iter(|| reference_c6aa1e775bcfcfa9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C9A279271B020FFE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c9a279271b020ffe(regime);
                    bencher.iter(|| native_c9a279271b020ffe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C9A279271B020FFE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c9a279271b020ffe(regime);
                    bencher.iter(|| rust_c9a279271b020ffe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C9A279271B020FFE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c9a279271b020ffe(regime);
                    bencher.iter(|| reference_c9a279271b020ffe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1E1411F4D45439DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1e1411f4d45439df(regime);
                    bencher.iter(|| native_1e1411f4d45439df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1E1411F4D45439DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1e1411f4d45439df(regime);
                    bencher.iter(|| rust_1e1411f4d45439df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1E1411F4D45439DF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1e1411f4d45439df(regime);
                    bencher.iter(|| reference_1e1411f4d45439df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1E3300487CD5856C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1e3300487cd5856c(regime);
                    bencher.iter(|| native_1e3300487cd5856c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1E3300487CD5856C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1e3300487cd5856c(regime);
                    bencher.iter(|| rust_1e3300487cd5856c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1E3300487CD5856C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1e3300487cd5856c(regime);
                    bencher.iter(|| reference_1e3300487cd5856c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_21CEE477086A0378.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_21cee477086a0378(regime);
                    bencher.iter(|| native_21cee477086a0378(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_21CEE477086A0378.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_21cee477086a0378(regime);
                    bencher.iter(|| rust_21cee477086a0378(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_21CEE477086A0378.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_21cee477086a0378(regime);
                    bencher.iter(|| reference_21cee477086a0378(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_855518D76BBFDBBD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_855518d76bbfdbbd(regime);
                    bencher.iter(|| native_855518d76bbfdbbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_855518D76BBFDBBD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_855518d76bbfdbbd(regime);
                    bencher.iter(|| rust_855518d76bbfdbbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_855518D76BBFDBBD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_855518d76bbfdbbd(regime);
                    bencher.iter(|| reference_855518d76bbfdbbd(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_1E67B8695AC93606 , REFERENCE_1E67B8695AC93606 , NATIVE_207EB9DBD308C34A , RUST_207EB9DBD308C34A , REFERENCE_207EB9DBD308C34A , RUST_3F1A3C1017D19AA3 , REFERENCE_3F1A3C1017D19AA3 , RUST_40526C1E90BFD08E , REFERENCE_40526C1E90BFD08E , RUST_6BDBC4A8BA7E7A62 , REFERENCE_6BDBC4A8BA7E7A62 , RUST_768FD41B02E0BD37 , REFERENCE_768FD41B02E0BD37 , NATIVE_956C2B5183C01916 , RUST_956C2B5183C01916 , REFERENCE_956C2B5183C01916 , RUST_A3F3A87A378C8E25 , REFERENCE_A3F3A87A378C8E25 , RUST_A5D99534F6657153 , REFERENCE_A5D99534F6657153 , RUST_B50A1520A966395D , REFERENCE_B50A1520A966395D , NATIVE_BB9180646CB99B6E , RUST_BB9180646CB99B6E , REFERENCE_BB9180646CB99B6E , RUST_DA2E241C0E615B25 , REFERENCE_DA2E241C0E615B25 , NATIVE_DA7A14ED31CA2CE8 , RUST_DA7A14ED31CA2CE8 , REFERENCE_DA7A14ED31CA2CE8 , NATIVE_4C1B8222634B7361 , RUST_4C1B8222634B7361 , REFERENCE_4C1B8222634B7361 , RUST_B8D1287EA62A4A0A , REFERENCE_B8D1287EA62A4A0A , NATIVE_5AA305EA3921022F , RUST_5AA305EA3921022F , REFERENCE_5AA305EA3921022F , RUST_11516E96A31021C3 , REFERENCE_11516E96A31021C3 , RUST_2C7081A584BD349B , REFERENCE_2C7081A584BD349B , NATIVE_4FE821DB8B230655 , RUST_4FE821DB8B230655 , REFERENCE_4FE821DB8B230655 , RUST_5A04DCA96098F3CC , REFERENCE_5A04DCA96098F3CC , NATIVE_92937657B2F980D6 , RUST_92937657B2F980D6 , REFERENCE_92937657B2F980D6 , NATIVE_DCF9A59DBEF51826 , RUST_DCF9A59DBEF51826 , REFERENCE_DCF9A59DBEF51826 , NATIVE_08D3B3FDC98AEBB1 , RUST_08D3B3FDC98AEBB1 , REFERENCE_08D3B3FDC98AEBB1 , NATIVE_2096A3C54BEB9647 , RUST_2096A3C54BEB9647 , REFERENCE_2096A3C54BEB9647 , NATIVE_2C82399856706296 , RUST_2C82399856706296 , REFERENCE_2C82399856706296 , NATIVE_C3035E5AEE1CE02F , RUST_C3035E5AEE1CE02F , REFERENCE_C3035E5AEE1CE02F , NATIVE_C6AA1E775BCFCFA9 , RUST_C6AA1E775BCFCFA9 , REFERENCE_C6AA1E775BCFCFA9 , NATIVE_C9A279271B020FFE , RUST_C9A279271B020FFE , REFERENCE_C9A279271B020FFE , NATIVE_1E1411F4D45439DF , RUST_1E1411F4D45439DF , REFERENCE_1E1411F4D45439DF , NATIVE_1E3300487CD5856C , RUST_1E3300487CD5856C , REFERENCE_1E3300487CD5856C , NATIVE_21CEE477086A0378 , RUST_21CEE477086A0378 , REFERENCE_21CEE477086A0378 , NATIVE_855518D76BBFDBBD , RUST_855518D76BBFDBBD , REFERENCE_855518D76BBFDBBD] , } , } ,);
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
