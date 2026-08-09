//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_repeat_unicode_003";
regexity::regex!(Native0, "\\s*\\S+\\s*", dialect = Python);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\s*\\S+\\s*", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    ".*.output_hypernetworks_mlps.(\\d+).layers.(\\d+).*",
    dialect = Python
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    ".*.output_hypernetworks_mlps.(\\d+).layers.(\\d+).*",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, ".*MAJOR_BRANCH_DATE=(.+).*", dialect = Python);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, ".*MAJOR_BRANCH_DATE=(.+).*", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "\\s*revision=\"(\\d+)\"", dialect = Python);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\s*revision=\"(\\d+)\"", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, ".*Physical: ([0-9]*) Kbytes.*", dialect = Python);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, ".*Physical: ([0-9]*) Kbytes.*", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, ".*layer_(\\d*).*", dialect = Python);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, ".*layer_(\\d*).*", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\s*<(.*)>(.*)", dialect = Python);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\s*<(.*)>(.*)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, ".*, depth=(.*)pt", dialect = Python);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, ".*, depth=(.*)pt", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, ".*Ethernet", dialect = Python);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, ".*Ethernet", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, ".*/SQLiteDatabase;", dialect = Python);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, ".*/SQLiteDatabase;", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\s*\\)", dialect = Python);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\s*\\)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\\s*SELECT", dialect = Python);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\s*SELECT", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\s*muzzle\\s+\"([^\"]+)\"", dialect = Python);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\s*muzzle\\s+\"([^\"]+)\"", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\s*\\[\\[\\d+\\]\\]\\(", dialect = Python);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\s*\\[\\[\\d+\\]\\]\\(", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, ".*/changelog/unreleased_\\d{2}", dialect = Python);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, ".*/changelog/unreleased_\\d{2}", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, ".*\\.__.*?__", dialect = Python);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, ".*\\.__.*?__", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "\\s*include\\s*(\\'|\")(?P<name>[^\\'\"]*)(\\'|\")",
    dialect = Python
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "\\s*include\\s*(\\'|\")(?P<name>[^\\'\"]*)(\\'|\")",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "\\s*\\(\\s*(?P<name>\\w+)\\s*\\)",
    dialect = Python
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\s*\\(\\s*(?P<name>\\w+)\\s*\\)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "\\s*bind\\(\\s*(?P<lang>[^,]+)\\s*,\\s*name\\s*=\\s*\"(?P<lang_name>[^\"]+)\"\\s*\\)",
    dialect = Python
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "\\s*bind\\(\\s*(?P<lang>[^,]+)\\s*,\\s*name\\s*=\\s*\"(?P<lang_name>[^\"]+)\"\\s*\\)",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, ".*cuda/lib.*", dialect = Python);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, ".*cuda/lib.*", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, ".*bind.*\"", dialect = Python);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, ".*bind.*\"", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    ".*note:.*is clipping its content",
    dialect = Python
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, ".*note:.*is clipping its content", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\s*<\\?xml[^>]*\\?>", dialect = Python);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\s*<\\?xml[^>]*\\?>", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "\\s*python\\s*module\\s*(?P<name>[\\w_]*?__user__[\\w_]*)",
    dialect = Python
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "\\s*python\\s*module\\s*(?P<name>[\\w_]*?__user__[\\w_]*)",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "\\s*python\\s*module\\s*(?P<name>[\\w_]+)",
    dialect = Python
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "\\s*python\\s*module\\s*(?P<name>[\\w_]+)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, ".*\\].*\\[.*", dialect = Python);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, ".*\\].*\\[.*", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, ".*_projection.(\\d+).*", dialect = Python);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, ".*_projection.(\\d+).*", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, ".*sequential.(\\d+).*", dialect = Python);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, ".*sequential.(\\d+).*", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "(?:https:\\/\\/dev\\.azure\\.com\\/ansible\\/ansible\\/_build\\/results\\?buildId=)?(\\d+)",
    dialect = Python
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "(?:https:\\/\\/dev\\.azure\\.com\\/ansible\\/ansible\\/_build\\/results\\?buildId=)?(\\d+)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "\\.?[^.]*", dialect = Python);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\.?[^.]*", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\+?\\d*\\.(\\d+)f", dialect = Python);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\+?\\d*\\.(\\d+)f", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "(?:model\\.)?layers\\.(?P<bid>\\d+)\\.mlp\\.e_score_correction_bias",
    dialect = Python
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "(?:model\\.)?layers\\.(?P<bid>\\d+)\\.mlp\\.e_score_correction_bias",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 8268usize,
        id: "51242e644994e3c1",
        pattern: "\\s*\\S+\\s*",
        engine: "Python re",
        url: "https://github.com/Textualize/rich/blob/9d8f9a372cc5916fd4781fec207ced7ddac2f08f/rich/_wrap.py#L9",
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
        index: 3436usize,
        id: "5a9b1c8a4a3f66e1",
        pattern: ".*.output_hypernetworks_mlps.(\\d+).layers.(\\d+).*",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/models/edgetam/convert_edgetam_to_hf.py#L151",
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
        index: 15561usize,
        id: "0145f600e7fe12e9",
        pattern: ".*MAJOR_BRANCH_DATE=(.+).*",
        engine: "Python re",
        url: "https://github.com/nwjs/chromium.src/blob/ff3a0fee33accb70b2ad36a27eb5e6dd7c4a7a06/tools/metrics/histograms/generate_expired_histograms_array.py#L35",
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
        index: 8288usize,
        id: "7f40e7dc575539f2",
        pattern: "\\s*revision=\"(\\d+)\"",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_internal/vcs/subversion.py#L27",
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
        index: 3463usize,
        id: "7aaeca647d03a615",
        pattern: ".*Physical: ([0-9]*) Kbytes.*",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/facts/hardware/hpux.py#L119",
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
        index: 3516usize,
        id: "1406bec0642423cc",
        pattern: ".*layer_(\\d*).*",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/models/bloom/convert_bloom_original_checkpoint_to_pytorch.py#L64",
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
        index: 8228usize,
        id: "8684203dc18b47be",
        pattern: "\\s*<(.*)>(.*)",
        engine: "Python re",
        url: "https://github.com/aio-libs/aiohttp/blob/eb38b3cad06db0111bcfc637fae5bc6dfaa88ae9/aiohttp/client_reqrep.py#L493",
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
        index: 3435usize,
        id: "4c6cc118aeffd1da",
        pattern: ".*, depth=(.*)pt",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/ext/imgmath.py#L65",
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
        index: 3458usize,
        id: "2ac5b11e85e8d7aa",
        pattern: ".*Ethernet",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/facts/network/aix.py#L115",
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
        index: 15362usize,
        id: "6e8f0ecd715e38d4",
        pattern: ".*/SQLiteDatabase;",
        engine: "Python re",
        url: "https://github.com/gomesrocha/MobiSec/blob/b133221b6450ecd421f1d65588a07441278a0cda/androbugs/androbugs.py#L2335",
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
        index: 15463usize,
        id: "e40ce74b778a9e15",
        pattern: "\\s*\\)",
        engine: "Python re",
        url: "https://github.com/sunandha2/salary-truth-hyderabad/blob/e33c4faade8f55cb407d9734b939660ab6695b73/venv/Lib/site-packages/mistune/helpers.py#L26",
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
        index: 8236usize,
        id: "f466bac8bb40c8ee",
        pattern: "\\s*SELECT",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/engine/default.py#L113",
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
        index: 15019usize,
        id: "aec1ff0e014cc3fd",
        pattern: "\\s*muzzle\\s+\"([^\"]+)\"",
        engine: "Python re",
        url: "https://github.com/jdolan/quetoo/blob/ac3490a628d09f037ca72f5e66b34033da69dcde/src/tools/objfu.py#L195",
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
        index: 15071usize,
        id: "fc8942d4c7eb7b6b",
        pattern: "\\s*\\[\\[\\d+\\]\\]\\(",
        engine: "Python re",
        url: "https://github.com/onyx-dot-app/onyx/blob/3f11d9ef3492f8beb3d8ae9895e8980f6c589712/backend/onyx/chat/process_message.py#L2093",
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
        index: 3440usize,
        id: "09dfdd5dbf6b1b22",
        pattern: ".*/changelog/unreleased_\\d{2}",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/tools/format_docs_code.py#L40",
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
        index: 3492usize,
        id: "173a3e71176564dc",
        pattern: ".*\\.__.*?__",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/core/completer.py#L2833",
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
        index: 8280usize,
        id: "d3f31e2f6165cacd",
        pattern: "\\s*include\\s*(\\'|\")(?P<name>[^\\'\"]*)(\\'|\")",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L379",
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
        index: 8254usize,
        id: "93b6b1579752ca56",
        pattern: "\\s*\\(\\s*(?P<name>\\w+)\\s*\\)",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L1882",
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
        index: 8277usize,
        id: "4a67379c67a3e808",
        pattern: "\\s*bind\\(\\s*(?P<lang>[^,]+)\\s*,\\s*name\\s*=\\s*\"(?P<lang_name>[^\"]+)\"\\s*\\)",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L695",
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
        index: 14907usize,
        id: "d965338d7b9b175e",
        pattern: ".*cuda/lib.*",
        engine: "Python re",
        url: "https://github.com/OpenNMT/OpenNMT-py/blob/97111d97551c24857076a4102eabdb468b35cff4/onmt/modules/sru.py#L61",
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
        index: 3510usize,
        id: "44559a91300ac5a0",
        pattern: ".*bind.*\"",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/facts/hardware/linux.py#L78",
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
        index: 14940usize,
        id: "75373f8d741c95fe",
        pattern: ".*note:.*is clipping its content",
        engine: "Python re",
        url: "https://github.com/charliegerard/Epoc.js/blob/e7a3d6c7d38269f8afc0f0129b4d25e05224e1b1/build/gyp-mac-tool#L83",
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
        index: 8230usize,
        id: "f949d5cd82e42163",
        pattern: "\\s*<\\?xml[^>]*\\?>",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/pygments/util.py#L27",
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
        index: 8284usize,
        id: "2bfd8ada7cfcbbdf",
        pattern: "\\s*python\\s*module\\s*(?P<name>[\\w_]*?__user__[\\w_]*)",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/auxfuncs.py#L937",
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
        index: 8285usize,
        id: "189bc91a3c5fba96",
        pattern: "\\s*python\\s*module\\s*(?P<name>[\\w_]+)",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/auxfuncs.py#L935",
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
        index: 3500usize,
        id: "6728c9e735a060f3",
        pattern: ".*\\].*\\[.*",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/dialects/mssql/base.py#L3061",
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
        index: 3508usize,
        id: "36d88ad456d6dc59",
        pattern: ".*_projection.(\\d+).*",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/models/clap/convert_clap_original_pytorch_to_hf.py#L77",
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
        index: 3521usize,
        id: "6e6fe6b27219ef4c",
        pattern: ".*sequential.(\\d+).*",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/models/clap/convert_clap_original_pytorch_to_hf.py#L72",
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
        index: 1097usize,
        id: "e3236989b28ea4ba",
        pattern: "(?:https:\\/\\/dev\\.azure\\.com\\/ansible\\/ansible\\/_build\\/results\\?buildId=)?(\\d+)",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/hacking/azp/download.py#L49",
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
        index: 6669usize,
        id: "b85f4c6bcd167302",
        pattern: "\\.?[^.]*",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/http/cookiejar.py#L1260",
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
        index: 6574usize,
        id: "aee046270f4866ad",
        pattern: "\\+?\\d*\\.(\\d+)f",
        engine: "Python re",
        url: "https://github.com/sympy/sympy/blob/5746517ff8774ae6a1de9c4addd23be77161c7f8/sympy/core/expr.py#L427",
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
        index: 1105usize,
        id: "c484effc3ff681ef",
        pattern: "(?:model\\.)?layers\\.(?P<bid>\\d+)\\.mlp\\.e_score_correction_bias",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/modeling_gguf_pytorch_utils.py#L407",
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
    fn setup_native_51242e644994e3c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_51242E644994E3C1,
        GROUP_NAME,
        "count_python_s_s_s_51242e644994e3c1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_51242e644994e3c1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_51242e644994e3c1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_51242e644994e3c1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_51242e644994e3c1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_51242e644994e3c1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_51242e644994e3c1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_51242e644994e3c1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_51242e644994e3c1)]
    #[bench::space_run(args = (8usize), setup = setup_native_51242e644994e3c1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_51242e644994e3c1)]
    #[bench::alternating(args = (10usize), setup = setup_native_51242e644994e3c1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_51242e644994e3c1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_51242e644994e3c1)]
    fn native_51242e644994e3c1(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_51242e644994e3c1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_51242e644994e3c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_51242E644994E3C1, GROUP_NAME, "count_rust_s_s_s_51242e644994e3c1")]
    #[bench::empty(args = (0usize), setup = setup_rust_51242e644994e3c1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_51242e644994e3c1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_51242e644994e3c1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_51242e644994e3c1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_51242e644994e3c1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_51242e644994e3c1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_51242e644994e3c1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_51242e644994e3c1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_51242e644994e3c1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_51242e644994e3c1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_51242e644994e3c1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_51242e644994e3c1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_51242e644994e3c1)]
    fn rust_51242e644994e3c1(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_51242e644994e3c1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_51242e644994e3c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_51242E644994E3C1,
        GROUP_NAME,
        "count_rust_s_s_s_51242e644994e3c1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_51242e644994e3c1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_51242e644994e3c1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_51242e644994e3c1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_51242e644994e3c1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_51242e644994e3c1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_51242e644994e3c1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_51242e644994e3c1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_51242e644994e3c1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_51242e644994e3c1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_51242e644994e3c1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_51242e644994e3c1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_51242e644994e3c1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_51242e644994e3c1)]
    fn reference_51242e644994e3c1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_51242e644994e3c1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5a9b1c8a4a3f66e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5A9B1C8A4A3F66E1,
        GROUP_NAME,
        "count_python_output_hypernetworks_mlps_d_5a9b1c8a4a3f66e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5a9b1c8a4a3f66e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5a9b1c8a4a3f66e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5a9b1c8a4a3f66e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5a9b1c8a4a3f66e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5a9b1c8a4a3f66e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5a9b1c8a4a3f66e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5a9b1c8a4a3f66e1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5a9b1c8a4a3f66e1)]
    #[bench::space_run(args = (8usize), setup = setup_native_5a9b1c8a4a3f66e1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5a9b1c8a4a3f66e1)]
    #[bench::alternating(args = (10usize), setup = setup_native_5a9b1c8a4a3f66e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5a9b1c8a4a3f66e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5a9b1c8a4a3f66e1)]
    fn native_5a9b1c8a4a3f66e1(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5a9b1c8a4a3f66e1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5a9b1c8a4a3f66e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5A9B1C8A4A3F66E1,
        GROUP_NAME,
        "count_rust_output_hypernetworks_mlps_d_5a9b1c8a4a3f66e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5a9b1c8a4a3f66e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5a9b1c8a4a3f66e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5a9b1c8a4a3f66e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5a9b1c8a4a3f66e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5a9b1c8a4a3f66e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5a9b1c8a4a3f66e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5a9b1c8a4a3f66e1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5a9b1c8a4a3f66e1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5a9b1c8a4a3f66e1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5a9b1c8a4a3f66e1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5a9b1c8a4a3f66e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5a9b1c8a4a3f66e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5a9b1c8a4a3f66e1)]
    fn rust_5a9b1c8a4a3f66e1(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5a9b1c8a4a3f66e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5a9b1c8a4a3f66e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5A9B1C8A4A3F66E1,
        GROUP_NAME,
        "count_rust_output_hypernetworks_mlps_d_5a9b1c8a4a3f66e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5a9b1c8a4a3f66e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5a9b1c8a4a3f66e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5a9b1c8a4a3f66e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5a9b1c8a4a3f66e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5a9b1c8a4a3f66e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5a9b1c8a4a3f66e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5a9b1c8a4a3f66e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5a9b1c8a4a3f66e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5a9b1c8a4a3f66e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5a9b1c8a4a3f66e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5a9b1c8a4a3f66e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5a9b1c8a4a3f66e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5a9b1c8a4a3f66e1)]
    fn reference_5a9b1c8a4a3f66e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5a9b1c8a4a3f66e1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0145f600e7fe12e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0145F600E7FE12E9,
        GROUP_NAME,
        "count_python_major_branch_date_0145f600e7fe12e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0145f600e7fe12e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0145f600e7fe12e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0145f600e7fe12e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0145f600e7fe12e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0145f600e7fe12e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0145f600e7fe12e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0145f600e7fe12e9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0145f600e7fe12e9)]
    #[bench::space_run(args = (8usize), setup = setup_native_0145f600e7fe12e9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0145f600e7fe12e9)]
    #[bench::alternating(args = (10usize), setup = setup_native_0145f600e7fe12e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0145f600e7fe12e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0145f600e7fe12e9)]
    fn native_0145f600e7fe12e9(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0145f600e7fe12e9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0145f600e7fe12e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0145F600E7FE12E9,
        GROUP_NAME,
        "count_rust_major_branch_date_0145f600e7fe12e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0145f600e7fe12e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0145f600e7fe12e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0145f600e7fe12e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0145f600e7fe12e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0145f600e7fe12e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0145f600e7fe12e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0145f600e7fe12e9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0145f600e7fe12e9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0145f600e7fe12e9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0145f600e7fe12e9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0145f600e7fe12e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0145f600e7fe12e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0145f600e7fe12e9)]
    fn rust_0145f600e7fe12e9(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0145f600e7fe12e9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0145f600e7fe12e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0145F600E7FE12E9,
        GROUP_NAME,
        "count_rust_major_branch_date_0145f600e7fe12e9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0145f600e7fe12e9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0145f600e7fe12e9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0145f600e7fe12e9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0145f600e7fe12e9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0145f600e7fe12e9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0145f600e7fe12e9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0145f600e7fe12e9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0145f600e7fe12e9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0145f600e7fe12e9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0145f600e7fe12e9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0145f600e7fe12e9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0145f600e7fe12e9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0145f600e7fe12e9)]
    fn reference_0145f600e7fe12e9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0145f600e7fe12e9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7f40e7dc575539f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7F40E7DC575539F2,
        GROUP_NAME,
        "count_python_s_revision_d_7f40e7dc575539f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7f40e7dc575539f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7f40e7dc575539f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7f40e7dc575539f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7f40e7dc575539f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7f40e7dc575539f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7f40e7dc575539f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7f40e7dc575539f2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7f40e7dc575539f2)]
    #[bench::space_run(args = (8usize), setup = setup_native_7f40e7dc575539f2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7f40e7dc575539f2)]
    #[bench::alternating(args = (10usize), setup = setup_native_7f40e7dc575539f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7f40e7dc575539f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7f40e7dc575539f2)]
    fn native_7f40e7dc575539f2(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7f40e7dc575539f2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7f40e7dc575539f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7F40E7DC575539F2,
        GROUP_NAME,
        "count_rust_s_revision_d_7f40e7dc575539f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7f40e7dc575539f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7f40e7dc575539f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7f40e7dc575539f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7f40e7dc575539f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7f40e7dc575539f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7f40e7dc575539f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7f40e7dc575539f2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7f40e7dc575539f2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7f40e7dc575539f2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7f40e7dc575539f2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7f40e7dc575539f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7f40e7dc575539f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7f40e7dc575539f2)]
    fn rust_7f40e7dc575539f2(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7f40e7dc575539f2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7f40e7dc575539f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7F40E7DC575539F2,
        GROUP_NAME,
        "count_rust_s_revision_d_7f40e7dc575539f2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7f40e7dc575539f2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7f40e7dc575539f2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7f40e7dc575539f2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7f40e7dc575539f2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7f40e7dc575539f2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7f40e7dc575539f2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7f40e7dc575539f2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7f40e7dc575539f2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7f40e7dc575539f2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7f40e7dc575539f2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7f40e7dc575539f2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7f40e7dc575539f2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7f40e7dc575539f2)]
    fn reference_7f40e7dc575539f2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7f40e7dc575539f2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7aaeca647d03a615(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7AAECA647D03A615,
        GROUP_NAME,
        "count_python_physical_0_9_kbytes_7aaeca647d03a615"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7aaeca647d03a615)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7aaeca647d03a615)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7aaeca647d03a615)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7aaeca647d03a615)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7aaeca647d03a615)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7aaeca647d03a615)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7aaeca647d03a615)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7aaeca647d03a615)]
    #[bench::space_run(args = (8usize), setup = setup_native_7aaeca647d03a615)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7aaeca647d03a615)]
    #[bench::alternating(args = (10usize), setup = setup_native_7aaeca647d03a615)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7aaeca647d03a615)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7aaeca647d03a615)]
    fn native_7aaeca647d03a615(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7aaeca647d03a615"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7aaeca647d03a615(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7AAECA647D03A615,
        GROUP_NAME,
        "count_rust_physical_0_9_kbytes_7aaeca647d03a615"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7aaeca647d03a615)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7aaeca647d03a615)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7aaeca647d03a615)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7aaeca647d03a615)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7aaeca647d03a615)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7aaeca647d03a615)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7aaeca647d03a615)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7aaeca647d03a615)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7aaeca647d03a615)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7aaeca647d03a615)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7aaeca647d03a615)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7aaeca647d03a615)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7aaeca647d03a615)]
    fn rust_7aaeca647d03a615(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7aaeca647d03a615"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7aaeca647d03a615(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7AAECA647D03A615,
        GROUP_NAME,
        "count_rust_physical_0_9_kbytes_7aaeca647d03a615"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7aaeca647d03a615)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7aaeca647d03a615)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7aaeca647d03a615)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7aaeca647d03a615)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7aaeca647d03a615)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7aaeca647d03a615)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7aaeca647d03a615)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7aaeca647d03a615)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7aaeca647d03a615)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7aaeca647d03a615)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7aaeca647d03a615)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7aaeca647d03a615)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7aaeca647d03a615)]
    fn reference_7aaeca647d03a615(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7aaeca647d03a615"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1406bec0642423cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1406BEC0642423CC,
        GROUP_NAME,
        "count_python_layer_d_1406bec0642423cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1406bec0642423cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1406bec0642423cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1406bec0642423cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1406bec0642423cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1406bec0642423cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1406bec0642423cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1406bec0642423cc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1406bec0642423cc)]
    #[bench::space_run(args = (8usize), setup = setup_native_1406bec0642423cc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1406bec0642423cc)]
    #[bench::alternating(args = (10usize), setup = setup_native_1406bec0642423cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1406bec0642423cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1406bec0642423cc)]
    fn native_1406bec0642423cc(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1406bec0642423cc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1406bec0642423cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1406BEC0642423CC,
        GROUP_NAME,
        "count_rust_layer_d_1406bec0642423cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1406bec0642423cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1406bec0642423cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1406bec0642423cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1406bec0642423cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1406bec0642423cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1406bec0642423cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1406bec0642423cc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1406bec0642423cc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1406bec0642423cc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1406bec0642423cc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1406bec0642423cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1406bec0642423cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1406bec0642423cc)]
    fn rust_1406bec0642423cc(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1406bec0642423cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1406bec0642423cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1406BEC0642423CC,
        GROUP_NAME,
        "count_rust_layer_d_1406bec0642423cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1406bec0642423cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1406bec0642423cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1406bec0642423cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1406bec0642423cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1406bec0642423cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1406bec0642423cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1406bec0642423cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1406bec0642423cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1406bec0642423cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1406bec0642423cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1406bec0642423cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1406bec0642423cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1406bec0642423cc)]
    fn reference_1406bec0642423cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1406bec0642423cc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8684203dc18b47be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_8684203DC18B47BE, GROUP_NAME, "count_python_s_8684203dc18b47be")]
    #[bench::empty(args = (0usize), setup = setup_native_8684203dc18b47be)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8684203dc18b47be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8684203dc18b47be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8684203dc18b47be)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8684203dc18b47be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8684203dc18b47be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8684203dc18b47be)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8684203dc18b47be)]
    #[bench::space_run(args = (8usize), setup = setup_native_8684203dc18b47be)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8684203dc18b47be)]
    #[bench::alternating(args = (10usize), setup = setup_native_8684203dc18b47be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8684203dc18b47be)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8684203dc18b47be)]
    fn native_8684203dc18b47be(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8684203dc18b47be"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8684203dc18b47be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8684203DC18B47BE, GROUP_NAME, "count_rust_s_8684203dc18b47be")]
    #[bench::empty(args = (0usize), setup = setup_rust_8684203dc18b47be)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8684203dc18b47be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8684203dc18b47be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8684203dc18b47be)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8684203dc18b47be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8684203dc18b47be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8684203dc18b47be)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8684203dc18b47be)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8684203dc18b47be)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8684203dc18b47be)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8684203dc18b47be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8684203dc18b47be)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8684203dc18b47be)]
    fn rust_8684203dc18b47be(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8684203dc18b47be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8684203dc18b47be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8684203DC18B47BE,
        GROUP_NAME,
        "count_rust_s_8684203dc18b47be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8684203dc18b47be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8684203dc18b47be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8684203dc18b47be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8684203dc18b47be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8684203dc18b47be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8684203dc18b47be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8684203dc18b47be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8684203dc18b47be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8684203dc18b47be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8684203dc18b47be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8684203dc18b47be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8684203dc18b47be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8684203dc18b47be)]
    fn reference_8684203dc18b47be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8684203dc18b47be"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4c6cc118aeffd1da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4C6CC118AEFFD1DA,
        GROUP_NAME,
        "count_rust_depth_pt_4c6cc118aeffd1da"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4c6cc118aeffd1da)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4c6cc118aeffd1da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4c6cc118aeffd1da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4c6cc118aeffd1da)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4c6cc118aeffd1da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4c6cc118aeffd1da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4c6cc118aeffd1da)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4c6cc118aeffd1da)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4c6cc118aeffd1da)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4c6cc118aeffd1da)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4c6cc118aeffd1da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4c6cc118aeffd1da)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4c6cc118aeffd1da)]
    fn rust_4c6cc118aeffd1da(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4c6cc118aeffd1da"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4c6cc118aeffd1da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4C6CC118AEFFD1DA,
        GROUP_NAME,
        "count_rust_depth_pt_4c6cc118aeffd1da"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4c6cc118aeffd1da)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4c6cc118aeffd1da)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4c6cc118aeffd1da)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4c6cc118aeffd1da)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4c6cc118aeffd1da)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4c6cc118aeffd1da)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4c6cc118aeffd1da)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4c6cc118aeffd1da)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4c6cc118aeffd1da)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4c6cc118aeffd1da)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4c6cc118aeffd1da)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4c6cc118aeffd1da)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4c6cc118aeffd1da)]
    fn reference_4c6cc118aeffd1da(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4c6cc118aeffd1da"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2ac5b11e85e8d7aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2AC5B11E85E8D7AA,
        GROUP_NAME,
        "count_rust_ethernet_2ac5b11e85e8d7aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2ac5b11e85e8d7aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2ac5b11e85e8d7aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2ac5b11e85e8d7aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2ac5b11e85e8d7aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2ac5b11e85e8d7aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2ac5b11e85e8d7aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2ac5b11e85e8d7aa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2ac5b11e85e8d7aa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2ac5b11e85e8d7aa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2ac5b11e85e8d7aa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2ac5b11e85e8d7aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2ac5b11e85e8d7aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2ac5b11e85e8d7aa)]
    fn rust_2ac5b11e85e8d7aa(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2ac5b11e85e8d7aa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2ac5b11e85e8d7aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2AC5B11E85E8D7AA,
        GROUP_NAME,
        "count_rust_ethernet_2ac5b11e85e8d7aa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2ac5b11e85e8d7aa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2ac5b11e85e8d7aa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2ac5b11e85e8d7aa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2ac5b11e85e8d7aa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2ac5b11e85e8d7aa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2ac5b11e85e8d7aa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2ac5b11e85e8d7aa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2ac5b11e85e8d7aa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2ac5b11e85e8d7aa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2ac5b11e85e8d7aa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2ac5b11e85e8d7aa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2ac5b11e85e8d7aa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2ac5b11e85e8d7aa)]
    fn reference_2ac5b11e85e8d7aa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2ac5b11e85e8d7aa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6e8f0ecd715e38d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6E8F0ECD715E38D4,
        GROUP_NAME,
        "count_rust_sqlitedatabase_6e8f0ecd715e38d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6e8f0ecd715e38d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6e8f0ecd715e38d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6e8f0ecd715e38d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6e8f0ecd715e38d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6e8f0ecd715e38d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6e8f0ecd715e38d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6e8f0ecd715e38d4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6e8f0ecd715e38d4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6e8f0ecd715e38d4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6e8f0ecd715e38d4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6e8f0ecd715e38d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6e8f0ecd715e38d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6e8f0ecd715e38d4)]
    fn rust_6e8f0ecd715e38d4(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6e8f0ecd715e38d4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6e8f0ecd715e38d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6E8F0ECD715E38D4,
        GROUP_NAME,
        "count_rust_sqlitedatabase_6e8f0ecd715e38d4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6e8f0ecd715e38d4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6e8f0ecd715e38d4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6e8f0ecd715e38d4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6e8f0ecd715e38d4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6e8f0ecd715e38d4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6e8f0ecd715e38d4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6e8f0ecd715e38d4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6e8f0ecd715e38d4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6e8f0ecd715e38d4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6e8f0ecd715e38d4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6e8f0ecd715e38d4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6e8f0ecd715e38d4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6e8f0ecd715e38d4)]
    fn reference_6e8f0ecd715e38d4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6e8f0ecd715e38d4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e40ce74b778a9e15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_E40CE74B778A9E15, GROUP_NAME, "count_python_s_e40ce74b778a9e15")]
    #[bench::empty(args = (0usize), setup = setup_native_e40ce74b778a9e15)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e40ce74b778a9e15)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e40ce74b778a9e15)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e40ce74b778a9e15)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e40ce74b778a9e15)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e40ce74b778a9e15)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e40ce74b778a9e15)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e40ce74b778a9e15)]
    #[bench::space_run(args = (8usize), setup = setup_native_e40ce74b778a9e15)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e40ce74b778a9e15)]
    #[bench::alternating(args = (10usize), setup = setup_native_e40ce74b778a9e15)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e40ce74b778a9e15)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e40ce74b778a9e15)]
    fn native_e40ce74b778a9e15(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e40ce74b778a9e15"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e40ce74b778a9e15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E40CE74B778A9E15, GROUP_NAME, "count_rust_s_e40ce74b778a9e15")]
    #[bench::empty(args = (0usize), setup = setup_rust_e40ce74b778a9e15)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e40ce74b778a9e15)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e40ce74b778a9e15)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e40ce74b778a9e15)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e40ce74b778a9e15)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e40ce74b778a9e15)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e40ce74b778a9e15)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e40ce74b778a9e15)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e40ce74b778a9e15)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e40ce74b778a9e15)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e40ce74b778a9e15)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e40ce74b778a9e15)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e40ce74b778a9e15)]
    fn rust_e40ce74b778a9e15(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e40ce74b778a9e15"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e40ce74b778a9e15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E40CE74B778A9E15,
        GROUP_NAME,
        "count_rust_s_e40ce74b778a9e15"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e40ce74b778a9e15)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e40ce74b778a9e15)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e40ce74b778a9e15)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e40ce74b778a9e15)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e40ce74b778a9e15)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e40ce74b778a9e15)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e40ce74b778a9e15)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e40ce74b778a9e15)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e40ce74b778a9e15)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e40ce74b778a9e15)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e40ce74b778a9e15)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e40ce74b778a9e15)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e40ce74b778a9e15)]
    fn reference_e40ce74b778a9e15(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e40ce74b778a9e15"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f466bac8bb40c8ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F466BAC8BB40C8EE,
        GROUP_NAME,
        "count_python_s_select_f466bac8bb40c8ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f466bac8bb40c8ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f466bac8bb40c8ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f466bac8bb40c8ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f466bac8bb40c8ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f466bac8bb40c8ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f466bac8bb40c8ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f466bac8bb40c8ee)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f466bac8bb40c8ee)]
    #[bench::space_run(args = (8usize), setup = setup_native_f466bac8bb40c8ee)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f466bac8bb40c8ee)]
    #[bench::alternating(args = (10usize), setup = setup_native_f466bac8bb40c8ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f466bac8bb40c8ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f466bac8bb40c8ee)]
    fn native_f466bac8bb40c8ee(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f466bac8bb40c8ee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f466bac8bb40c8ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F466BAC8BB40C8EE,
        GROUP_NAME,
        "count_rust_s_select_f466bac8bb40c8ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f466bac8bb40c8ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f466bac8bb40c8ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f466bac8bb40c8ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f466bac8bb40c8ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f466bac8bb40c8ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f466bac8bb40c8ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f466bac8bb40c8ee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f466bac8bb40c8ee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f466bac8bb40c8ee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f466bac8bb40c8ee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f466bac8bb40c8ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f466bac8bb40c8ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f466bac8bb40c8ee)]
    fn rust_f466bac8bb40c8ee(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f466bac8bb40c8ee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f466bac8bb40c8ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F466BAC8BB40C8EE,
        GROUP_NAME,
        "count_rust_s_select_f466bac8bb40c8ee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f466bac8bb40c8ee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f466bac8bb40c8ee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f466bac8bb40c8ee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f466bac8bb40c8ee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f466bac8bb40c8ee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f466bac8bb40c8ee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f466bac8bb40c8ee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f466bac8bb40c8ee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f466bac8bb40c8ee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f466bac8bb40c8ee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f466bac8bb40c8ee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f466bac8bb40c8ee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f466bac8bb40c8ee)]
    fn reference_f466bac8bb40c8ee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f466bac8bb40c8ee"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aec1ff0e014cc3fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AEC1FF0E014CC3FD,
        GROUP_NAME,
        "count_python_s_muzzle_s_aec1ff0e014cc3fd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aec1ff0e014cc3fd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aec1ff0e014cc3fd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aec1ff0e014cc3fd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aec1ff0e014cc3fd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aec1ff0e014cc3fd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aec1ff0e014cc3fd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aec1ff0e014cc3fd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aec1ff0e014cc3fd)]
    #[bench::space_run(args = (8usize), setup = setup_native_aec1ff0e014cc3fd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aec1ff0e014cc3fd)]
    #[bench::alternating(args = (10usize), setup = setup_native_aec1ff0e014cc3fd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aec1ff0e014cc3fd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aec1ff0e014cc3fd)]
    fn native_aec1ff0e014cc3fd(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aec1ff0e014cc3fd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aec1ff0e014cc3fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AEC1FF0E014CC3FD,
        GROUP_NAME,
        "count_rust_s_muzzle_s_aec1ff0e014cc3fd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aec1ff0e014cc3fd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aec1ff0e014cc3fd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aec1ff0e014cc3fd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aec1ff0e014cc3fd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aec1ff0e014cc3fd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aec1ff0e014cc3fd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aec1ff0e014cc3fd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aec1ff0e014cc3fd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aec1ff0e014cc3fd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aec1ff0e014cc3fd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aec1ff0e014cc3fd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aec1ff0e014cc3fd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aec1ff0e014cc3fd)]
    fn rust_aec1ff0e014cc3fd(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aec1ff0e014cc3fd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aec1ff0e014cc3fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AEC1FF0E014CC3FD,
        GROUP_NAME,
        "count_rust_s_muzzle_s_aec1ff0e014cc3fd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aec1ff0e014cc3fd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aec1ff0e014cc3fd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aec1ff0e014cc3fd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aec1ff0e014cc3fd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aec1ff0e014cc3fd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aec1ff0e014cc3fd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aec1ff0e014cc3fd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aec1ff0e014cc3fd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aec1ff0e014cc3fd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aec1ff0e014cc3fd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aec1ff0e014cc3fd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aec1ff0e014cc3fd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aec1ff0e014cc3fd)]
    fn reference_aec1ff0e014cc3fd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aec1ff0e014cc3fd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fc8942d4c7eb7b6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FC8942D4C7EB7B6B,
        GROUP_NAME,
        "count_python_s_d_fc8942d4c7eb7b6b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fc8942d4c7eb7b6b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fc8942d4c7eb7b6b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fc8942d4c7eb7b6b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fc8942d4c7eb7b6b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fc8942d4c7eb7b6b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fc8942d4c7eb7b6b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fc8942d4c7eb7b6b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fc8942d4c7eb7b6b)]
    #[bench::space_run(args = (8usize), setup = setup_native_fc8942d4c7eb7b6b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fc8942d4c7eb7b6b)]
    #[bench::alternating(args = (10usize), setup = setup_native_fc8942d4c7eb7b6b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fc8942d4c7eb7b6b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fc8942d4c7eb7b6b)]
    fn native_fc8942d4c7eb7b6b(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fc8942d4c7eb7b6b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fc8942d4c7eb7b6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FC8942D4C7EB7B6B, GROUP_NAME, "count_rust_s_d_fc8942d4c7eb7b6b")]
    #[bench::empty(args = (0usize), setup = setup_rust_fc8942d4c7eb7b6b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fc8942d4c7eb7b6b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fc8942d4c7eb7b6b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fc8942d4c7eb7b6b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fc8942d4c7eb7b6b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fc8942d4c7eb7b6b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fc8942d4c7eb7b6b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fc8942d4c7eb7b6b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fc8942d4c7eb7b6b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fc8942d4c7eb7b6b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fc8942d4c7eb7b6b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fc8942d4c7eb7b6b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fc8942d4c7eb7b6b)]
    fn rust_fc8942d4c7eb7b6b(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fc8942d4c7eb7b6b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fc8942d4c7eb7b6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FC8942D4C7EB7B6B,
        GROUP_NAME,
        "count_rust_s_d_fc8942d4c7eb7b6b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fc8942d4c7eb7b6b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fc8942d4c7eb7b6b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fc8942d4c7eb7b6b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fc8942d4c7eb7b6b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fc8942d4c7eb7b6b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fc8942d4c7eb7b6b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fc8942d4c7eb7b6b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fc8942d4c7eb7b6b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fc8942d4c7eb7b6b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fc8942d4c7eb7b6b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fc8942d4c7eb7b6b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fc8942d4c7eb7b6b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fc8942d4c7eb7b6b)]
    fn reference_fc8942d4c7eb7b6b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fc8942d4c7eb7b6b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09dfdd5dbf6b1b22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_09DFDD5DBF6B1B22,
        GROUP_NAME,
        "count_rust_changelog_unreleased_d_2_09dfdd5dbf6b1b22"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_09dfdd5dbf6b1b22)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09dfdd5dbf6b1b22)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09dfdd5dbf6b1b22)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09dfdd5dbf6b1b22)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09dfdd5dbf6b1b22)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09dfdd5dbf6b1b22)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09dfdd5dbf6b1b22)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09dfdd5dbf6b1b22)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09dfdd5dbf6b1b22)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09dfdd5dbf6b1b22)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09dfdd5dbf6b1b22)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09dfdd5dbf6b1b22)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09dfdd5dbf6b1b22)]
    fn rust_09dfdd5dbf6b1b22(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09dfdd5dbf6b1b22"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09dfdd5dbf6b1b22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09DFDD5DBF6B1B22,
        GROUP_NAME,
        "count_rust_changelog_unreleased_d_2_09dfdd5dbf6b1b22"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09dfdd5dbf6b1b22)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09dfdd5dbf6b1b22)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09dfdd5dbf6b1b22)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09dfdd5dbf6b1b22)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09dfdd5dbf6b1b22)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09dfdd5dbf6b1b22)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09dfdd5dbf6b1b22)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09dfdd5dbf6b1b22)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09dfdd5dbf6b1b22)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09dfdd5dbf6b1b22)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09dfdd5dbf6b1b22)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09dfdd5dbf6b1b22)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09dfdd5dbf6b1b22)]
    fn reference_09dfdd5dbf6b1b22(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09dfdd5dbf6b1b22"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_173a3e71176564dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_173A3E71176564DC,
        GROUP_NAME,
        "count_rust_pattern_173a3e71176564dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_173a3e71176564dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_173a3e71176564dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_173a3e71176564dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_173a3e71176564dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_173a3e71176564dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_173a3e71176564dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_173a3e71176564dc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_173a3e71176564dc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_173a3e71176564dc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_173a3e71176564dc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_173a3e71176564dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_173a3e71176564dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_173a3e71176564dc)]
    fn rust_173a3e71176564dc(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_173a3e71176564dc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_173a3e71176564dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_173A3E71176564DC,
        GROUP_NAME,
        "count_rust_pattern_173a3e71176564dc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_173a3e71176564dc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_173a3e71176564dc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_173a3e71176564dc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_173a3e71176564dc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_173a3e71176564dc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_173a3e71176564dc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_173a3e71176564dc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_173a3e71176564dc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_173a3e71176564dc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_173a3e71176564dc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_173a3e71176564dc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_173a3e71176564dc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_173a3e71176564dc)]
    fn reference_173a3e71176564dc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_173a3e71176564dc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d3f31e2f6165cacd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D3F31E2F6165CACD,
        GROUP_NAME,
        "count_python_s_include_s_p_d3f31e2f6165cacd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d3f31e2f6165cacd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d3f31e2f6165cacd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d3f31e2f6165cacd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d3f31e2f6165cacd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d3f31e2f6165cacd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d3f31e2f6165cacd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d3f31e2f6165cacd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d3f31e2f6165cacd)]
    #[bench::space_run(args = (8usize), setup = setup_native_d3f31e2f6165cacd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d3f31e2f6165cacd)]
    #[bench::alternating(args = (10usize), setup = setup_native_d3f31e2f6165cacd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d3f31e2f6165cacd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d3f31e2f6165cacd)]
    fn native_d3f31e2f6165cacd(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d3f31e2f6165cacd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d3f31e2f6165cacd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D3F31E2F6165CACD,
        GROUP_NAME,
        "count_rust_s_include_s_p_d3f31e2f6165cacd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d3f31e2f6165cacd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d3f31e2f6165cacd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d3f31e2f6165cacd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d3f31e2f6165cacd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d3f31e2f6165cacd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d3f31e2f6165cacd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d3f31e2f6165cacd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d3f31e2f6165cacd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d3f31e2f6165cacd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d3f31e2f6165cacd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d3f31e2f6165cacd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d3f31e2f6165cacd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d3f31e2f6165cacd)]
    fn rust_d3f31e2f6165cacd(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d3f31e2f6165cacd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d3f31e2f6165cacd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D3F31E2F6165CACD,
        GROUP_NAME,
        "count_rust_s_include_s_p_d3f31e2f6165cacd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d3f31e2f6165cacd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d3f31e2f6165cacd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d3f31e2f6165cacd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d3f31e2f6165cacd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d3f31e2f6165cacd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d3f31e2f6165cacd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d3f31e2f6165cacd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d3f31e2f6165cacd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d3f31e2f6165cacd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d3f31e2f6165cacd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d3f31e2f6165cacd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d3f31e2f6165cacd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d3f31e2f6165cacd)]
    fn reference_d3f31e2f6165cacd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d3f31e2f6165cacd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_93b6b1579752ca56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_93B6B1579752CA56,
        GROUP_NAME,
        "count_python_s_s_p_name_93b6b1579752ca56"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_93b6b1579752ca56)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_93b6b1579752ca56)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_93b6b1579752ca56)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_93b6b1579752ca56)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_93b6b1579752ca56)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_93b6b1579752ca56)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_93b6b1579752ca56)]
    #[bench::zero_run(args = (7usize), setup = setup_native_93b6b1579752ca56)]
    #[bench::space_run(args = (8usize), setup = setup_native_93b6b1579752ca56)]
    #[bench::newline_run(args = (9usize), setup = setup_native_93b6b1579752ca56)]
    #[bench::alternating(args = (10usize), setup = setup_native_93b6b1579752ca56)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_93b6b1579752ca56)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_93b6b1579752ca56)]
    fn native_93b6b1579752ca56(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_93b6b1579752ca56"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_93b6b1579752ca56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_93B6B1579752CA56,
        GROUP_NAME,
        "count_rust_s_s_p_name_93b6b1579752ca56"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_93b6b1579752ca56)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_93b6b1579752ca56)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_93b6b1579752ca56)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_93b6b1579752ca56)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_93b6b1579752ca56)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_93b6b1579752ca56)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_93b6b1579752ca56)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_93b6b1579752ca56)]
    #[bench::space_run(args = (8usize), setup = setup_rust_93b6b1579752ca56)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_93b6b1579752ca56)]
    #[bench::alternating(args = (10usize), setup = setup_rust_93b6b1579752ca56)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_93b6b1579752ca56)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_93b6b1579752ca56)]
    fn rust_93b6b1579752ca56(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_93b6b1579752ca56"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_93b6b1579752ca56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_93B6B1579752CA56,
        GROUP_NAME,
        "count_rust_s_s_p_name_93b6b1579752ca56"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_93b6b1579752ca56)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_93b6b1579752ca56)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_93b6b1579752ca56)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_93b6b1579752ca56)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_93b6b1579752ca56)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_93b6b1579752ca56)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_93b6b1579752ca56)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_93b6b1579752ca56)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_93b6b1579752ca56)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_93b6b1579752ca56)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_93b6b1579752ca56)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_93b6b1579752ca56)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_93b6b1579752ca56)]
    fn reference_93b6b1579752ca56(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_93b6b1579752ca56"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4a67379c67a3e808(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4A67379C67A3E808,
        GROUP_NAME,
        "count_python_s_bind_s_p_4a67379c67a3e808"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4a67379c67a3e808)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4a67379c67a3e808)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4a67379c67a3e808)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4a67379c67a3e808)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4a67379c67a3e808)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4a67379c67a3e808)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4a67379c67a3e808)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4a67379c67a3e808)]
    #[bench::space_run(args = (8usize), setup = setup_native_4a67379c67a3e808)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4a67379c67a3e808)]
    #[bench::alternating(args = (10usize), setup = setup_native_4a67379c67a3e808)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4a67379c67a3e808)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4a67379c67a3e808)]
    fn native_4a67379c67a3e808(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4a67379c67a3e808"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4a67379c67a3e808(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4A67379C67A3E808,
        GROUP_NAME,
        "count_rust_s_bind_s_p_4a67379c67a3e808"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4a67379c67a3e808)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4a67379c67a3e808)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4a67379c67a3e808)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4a67379c67a3e808)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4a67379c67a3e808)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4a67379c67a3e808)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4a67379c67a3e808)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4a67379c67a3e808)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4a67379c67a3e808)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4a67379c67a3e808)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4a67379c67a3e808)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4a67379c67a3e808)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4a67379c67a3e808)]
    fn rust_4a67379c67a3e808(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4a67379c67a3e808"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4a67379c67a3e808(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4A67379C67A3E808,
        GROUP_NAME,
        "count_rust_s_bind_s_p_4a67379c67a3e808"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4a67379c67a3e808)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4a67379c67a3e808)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4a67379c67a3e808)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4a67379c67a3e808)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4a67379c67a3e808)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4a67379c67a3e808)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4a67379c67a3e808)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4a67379c67a3e808)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4a67379c67a3e808)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4a67379c67a3e808)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4a67379c67a3e808)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4a67379c67a3e808)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4a67379c67a3e808)]
    fn reference_4a67379c67a3e808(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4a67379c67a3e808"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d965338d7b9b175e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D965338D7B9B175E,
        GROUP_NAME,
        "count_rust_cuda_lib_d965338d7b9b175e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d965338d7b9b175e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d965338d7b9b175e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d965338d7b9b175e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d965338d7b9b175e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d965338d7b9b175e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d965338d7b9b175e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d965338d7b9b175e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d965338d7b9b175e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d965338d7b9b175e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d965338d7b9b175e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d965338d7b9b175e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d965338d7b9b175e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d965338d7b9b175e)]
    fn rust_d965338d7b9b175e(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d965338d7b9b175e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d965338d7b9b175e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D965338D7B9B175E,
        GROUP_NAME,
        "count_rust_cuda_lib_d965338d7b9b175e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d965338d7b9b175e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d965338d7b9b175e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d965338d7b9b175e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d965338d7b9b175e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d965338d7b9b175e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d965338d7b9b175e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d965338d7b9b175e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d965338d7b9b175e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d965338d7b9b175e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d965338d7b9b175e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d965338d7b9b175e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d965338d7b9b175e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d965338d7b9b175e)]
    fn reference_d965338d7b9b175e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d965338d7b9b175e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_44559a91300ac5a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_44559A91300AC5A0, GROUP_NAME, "count_rust_bind_44559a91300ac5a0")]
    #[bench::empty(args = (0usize), setup = setup_rust_44559a91300ac5a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_44559a91300ac5a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_44559a91300ac5a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_44559a91300ac5a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_44559a91300ac5a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_44559a91300ac5a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_44559a91300ac5a0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_44559a91300ac5a0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_44559a91300ac5a0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_44559a91300ac5a0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_44559a91300ac5a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_44559a91300ac5a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_44559a91300ac5a0)]
    fn rust_44559a91300ac5a0(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_44559a91300ac5a0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_44559a91300ac5a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_44559A91300AC5A0,
        GROUP_NAME,
        "count_rust_bind_44559a91300ac5a0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_44559a91300ac5a0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_44559a91300ac5a0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_44559a91300ac5a0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_44559a91300ac5a0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_44559a91300ac5a0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_44559a91300ac5a0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_44559a91300ac5a0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_44559a91300ac5a0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_44559a91300ac5a0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_44559a91300ac5a0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_44559a91300ac5a0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_44559a91300ac5a0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_44559a91300ac5a0)]
    fn reference_44559a91300ac5a0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_44559a91300ac5a0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_75373f8d741c95fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_75373F8D741C95FE,
        GROUP_NAME,
        "count_rust_note_is_clipping_its_75373f8d741c95fe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_75373f8d741c95fe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_75373f8d741c95fe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_75373f8d741c95fe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_75373f8d741c95fe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_75373f8d741c95fe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_75373f8d741c95fe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_75373f8d741c95fe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_75373f8d741c95fe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_75373f8d741c95fe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_75373f8d741c95fe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_75373f8d741c95fe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_75373f8d741c95fe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_75373f8d741c95fe)]
    fn rust_75373f8d741c95fe(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_75373f8d741c95fe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_75373f8d741c95fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_75373F8D741C95FE,
        GROUP_NAME,
        "count_rust_note_is_clipping_its_75373f8d741c95fe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_75373f8d741c95fe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_75373f8d741c95fe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_75373f8d741c95fe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_75373f8d741c95fe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_75373f8d741c95fe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_75373f8d741c95fe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_75373f8d741c95fe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_75373f8d741c95fe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_75373f8d741c95fe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_75373f8d741c95fe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_75373f8d741c95fe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_75373f8d741c95fe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_75373f8d741c95fe)]
    fn reference_75373f8d741c95fe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_75373f8d741c95fe"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f949d5cd82e42163(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F949D5CD82E42163,
        GROUP_NAME,
        "count_python_s_xml_f949d5cd82e42163"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f949d5cd82e42163)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f949d5cd82e42163)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f949d5cd82e42163)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f949d5cd82e42163)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f949d5cd82e42163)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f949d5cd82e42163)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f949d5cd82e42163)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f949d5cd82e42163)]
    #[bench::space_run(args = (8usize), setup = setup_native_f949d5cd82e42163)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f949d5cd82e42163)]
    #[bench::alternating(args = (10usize), setup = setup_native_f949d5cd82e42163)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f949d5cd82e42163)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f949d5cd82e42163)]
    fn native_f949d5cd82e42163(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f949d5cd82e42163"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f949d5cd82e42163(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F949D5CD82E42163, GROUP_NAME, "count_rust_s_xml_f949d5cd82e42163")]
    #[bench::empty(args = (0usize), setup = setup_rust_f949d5cd82e42163)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f949d5cd82e42163)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f949d5cd82e42163)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f949d5cd82e42163)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f949d5cd82e42163)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f949d5cd82e42163)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f949d5cd82e42163)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f949d5cd82e42163)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f949d5cd82e42163)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f949d5cd82e42163)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f949d5cd82e42163)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f949d5cd82e42163)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f949d5cd82e42163)]
    fn rust_f949d5cd82e42163(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f949d5cd82e42163"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f949d5cd82e42163(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F949D5CD82E42163,
        GROUP_NAME,
        "count_rust_s_xml_f949d5cd82e42163"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f949d5cd82e42163)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f949d5cd82e42163)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f949d5cd82e42163)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f949d5cd82e42163)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f949d5cd82e42163)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f949d5cd82e42163)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f949d5cd82e42163)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f949d5cd82e42163)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f949d5cd82e42163)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f949d5cd82e42163)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f949d5cd82e42163)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f949d5cd82e42163)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f949d5cd82e42163)]
    fn reference_f949d5cd82e42163(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f949d5cd82e42163"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2bfd8ada7cfcbbdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2BFD8ADA7CFCBBDF,
        GROUP_NAME,
        "count_python_s_python_s_module_2bfd8ada7cfcbbdf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2bfd8ada7cfcbbdf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2bfd8ada7cfcbbdf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2bfd8ada7cfcbbdf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2bfd8ada7cfcbbdf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2bfd8ada7cfcbbdf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2bfd8ada7cfcbbdf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2bfd8ada7cfcbbdf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2bfd8ada7cfcbbdf)]
    #[bench::space_run(args = (8usize), setup = setup_native_2bfd8ada7cfcbbdf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2bfd8ada7cfcbbdf)]
    #[bench::alternating(args = (10usize), setup = setup_native_2bfd8ada7cfcbbdf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2bfd8ada7cfcbbdf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2bfd8ada7cfcbbdf)]
    fn native_2bfd8ada7cfcbbdf(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2bfd8ada7cfcbbdf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2bfd8ada7cfcbbdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2BFD8ADA7CFCBBDF,
        GROUP_NAME,
        "count_rust_s_python_s_module_2bfd8ada7cfcbbdf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2bfd8ada7cfcbbdf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2bfd8ada7cfcbbdf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2bfd8ada7cfcbbdf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2bfd8ada7cfcbbdf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2bfd8ada7cfcbbdf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2bfd8ada7cfcbbdf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2bfd8ada7cfcbbdf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2bfd8ada7cfcbbdf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2bfd8ada7cfcbbdf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2bfd8ada7cfcbbdf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2bfd8ada7cfcbbdf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2bfd8ada7cfcbbdf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2bfd8ada7cfcbbdf)]
    fn rust_2bfd8ada7cfcbbdf(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2bfd8ada7cfcbbdf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2bfd8ada7cfcbbdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2BFD8ADA7CFCBBDF,
        GROUP_NAME,
        "count_rust_s_python_s_module_2bfd8ada7cfcbbdf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2bfd8ada7cfcbbdf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2bfd8ada7cfcbbdf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2bfd8ada7cfcbbdf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2bfd8ada7cfcbbdf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2bfd8ada7cfcbbdf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2bfd8ada7cfcbbdf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2bfd8ada7cfcbbdf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2bfd8ada7cfcbbdf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2bfd8ada7cfcbbdf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2bfd8ada7cfcbbdf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2bfd8ada7cfcbbdf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2bfd8ada7cfcbbdf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2bfd8ada7cfcbbdf)]
    fn reference_2bfd8ada7cfcbbdf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2bfd8ada7cfcbbdf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_189bc91a3c5fba96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_189BC91A3C5FBA96,
        GROUP_NAME,
        "count_python_s_python_s_module_189bc91a3c5fba96"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_189bc91a3c5fba96)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_189bc91a3c5fba96)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_189bc91a3c5fba96)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_189bc91a3c5fba96)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_189bc91a3c5fba96)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_189bc91a3c5fba96)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_189bc91a3c5fba96)]
    #[bench::zero_run(args = (7usize), setup = setup_native_189bc91a3c5fba96)]
    #[bench::space_run(args = (8usize), setup = setup_native_189bc91a3c5fba96)]
    #[bench::newline_run(args = (9usize), setup = setup_native_189bc91a3c5fba96)]
    #[bench::alternating(args = (10usize), setup = setup_native_189bc91a3c5fba96)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_189bc91a3c5fba96)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_189bc91a3c5fba96)]
    fn native_189bc91a3c5fba96(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_189bc91a3c5fba96"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_189bc91a3c5fba96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_189BC91A3C5FBA96,
        GROUP_NAME,
        "count_rust_s_python_s_module_189bc91a3c5fba96"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_189bc91a3c5fba96)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_189bc91a3c5fba96)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_189bc91a3c5fba96)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_189bc91a3c5fba96)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_189bc91a3c5fba96)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_189bc91a3c5fba96)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_189bc91a3c5fba96)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_189bc91a3c5fba96)]
    #[bench::space_run(args = (8usize), setup = setup_rust_189bc91a3c5fba96)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_189bc91a3c5fba96)]
    #[bench::alternating(args = (10usize), setup = setup_rust_189bc91a3c5fba96)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_189bc91a3c5fba96)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_189bc91a3c5fba96)]
    fn rust_189bc91a3c5fba96(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_189bc91a3c5fba96"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_189bc91a3c5fba96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_189BC91A3C5FBA96,
        GROUP_NAME,
        "count_rust_s_python_s_module_189bc91a3c5fba96"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_189bc91a3c5fba96)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_189bc91a3c5fba96)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_189bc91a3c5fba96)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_189bc91a3c5fba96)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_189bc91a3c5fba96)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_189bc91a3c5fba96)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_189bc91a3c5fba96)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_189bc91a3c5fba96)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_189bc91a3c5fba96)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_189bc91a3c5fba96)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_189bc91a3c5fba96)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_189bc91a3c5fba96)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_189bc91a3c5fba96)]
    fn reference_189bc91a3c5fba96(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_189bc91a3c5fba96"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6728c9e735a060f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6728C9E735A060F3,
        GROUP_NAME,
        "count_rust_pattern_6728c9e735a060f3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6728c9e735a060f3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6728c9e735a060f3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6728c9e735a060f3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6728c9e735a060f3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6728c9e735a060f3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6728c9e735a060f3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6728c9e735a060f3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6728c9e735a060f3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6728c9e735a060f3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6728c9e735a060f3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6728c9e735a060f3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6728c9e735a060f3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6728c9e735a060f3)]
    fn rust_6728c9e735a060f3(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6728c9e735a060f3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6728c9e735a060f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6728C9E735A060F3,
        GROUP_NAME,
        "count_rust_pattern_6728c9e735a060f3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6728c9e735a060f3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6728c9e735a060f3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6728c9e735a060f3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6728c9e735a060f3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6728c9e735a060f3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6728c9e735a060f3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6728c9e735a060f3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6728c9e735a060f3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6728c9e735a060f3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6728c9e735a060f3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6728c9e735a060f3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6728c9e735a060f3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6728c9e735a060f3)]
    fn reference_6728c9e735a060f3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6728c9e735a060f3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_36d88ad456d6dc59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_36D88AD456D6DC59,
        GROUP_NAME,
        "count_python_projection_d_36d88ad456d6dc59"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_36d88ad456d6dc59)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_36d88ad456d6dc59)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_36d88ad456d6dc59)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_36d88ad456d6dc59)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_36d88ad456d6dc59)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_36d88ad456d6dc59)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_36d88ad456d6dc59)]
    #[bench::zero_run(args = (7usize), setup = setup_native_36d88ad456d6dc59)]
    #[bench::space_run(args = (8usize), setup = setup_native_36d88ad456d6dc59)]
    #[bench::newline_run(args = (9usize), setup = setup_native_36d88ad456d6dc59)]
    #[bench::alternating(args = (10usize), setup = setup_native_36d88ad456d6dc59)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_36d88ad456d6dc59)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_36d88ad456d6dc59)]
    fn native_36d88ad456d6dc59(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_36d88ad456d6dc59"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_36d88ad456d6dc59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_36D88AD456D6DC59,
        GROUP_NAME,
        "count_rust_projection_d_36d88ad456d6dc59"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_36d88ad456d6dc59)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_36d88ad456d6dc59)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_36d88ad456d6dc59)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_36d88ad456d6dc59)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_36d88ad456d6dc59)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_36d88ad456d6dc59)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_36d88ad456d6dc59)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_36d88ad456d6dc59)]
    #[bench::space_run(args = (8usize), setup = setup_rust_36d88ad456d6dc59)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_36d88ad456d6dc59)]
    #[bench::alternating(args = (10usize), setup = setup_rust_36d88ad456d6dc59)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_36d88ad456d6dc59)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_36d88ad456d6dc59)]
    fn rust_36d88ad456d6dc59(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_36d88ad456d6dc59"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_36d88ad456d6dc59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_36D88AD456D6DC59,
        GROUP_NAME,
        "count_rust_projection_d_36d88ad456d6dc59"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_36d88ad456d6dc59)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_36d88ad456d6dc59)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_36d88ad456d6dc59)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_36d88ad456d6dc59)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_36d88ad456d6dc59)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_36d88ad456d6dc59)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_36d88ad456d6dc59)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_36d88ad456d6dc59)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_36d88ad456d6dc59)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_36d88ad456d6dc59)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_36d88ad456d6dc59)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_36d88ad456d6dc59)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_36d88ad456d6dc59)]
    fn reference_36d88ad456d6dc59(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_36d88ad456d6dc59"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6e6fe6b27219ef4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6E6FE6B27219EF4C,
        GROUP_NAME,
        "count_python_sequential_d_6e6fe6b27219ef4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6e6fe6b27219ef4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6e6fe6b27219ef4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6e6fe6b27219ef4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6e6fe6b27219ef4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6e6fe6b27219ef4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6e6fe6b27219ef4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6e6fe6b27219ef4c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6e6fe6b27219ef4c)]
    #[bench::space_run(args = (8usize), setup = setup_native_6e6fe6b27219ef4c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6e6fe6b27219ef4c)]
    #[bench::alternating(args = (10usize), setup = setup_native_6e6fe6b27219ef4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6e6fe6b27219ef4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6e6fe6b27219ef4c)]
    fn native_6e6fe6b27219ef4c(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6e6fe6b27219ef4c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6e6fe6b27219ef4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6E6FE6B27219EF4C,
        GROUP_NAME,
        "count_rust_sequential_d_6e6fe6b27219ef4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6e6fe6b27219ef4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6e6fe6b27219ef4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6e6fe6b27219ef4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6e6fe6b27219ef4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6e6fe6b27219ef4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6e6fe6b27219ef4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6e6fe6b27219ef4c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6e6fe6b27219ef4c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6e6fe6b27219ef4c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6e6fe6b27219ef4c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6e6fe6b27219ef4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6e6fe6b27219ef4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6e6fe6b27219ef4c)]
    fn rust_6e6fe6b27219ef4c(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6e6fe6b27219ef4c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6e6fe6b27219ef4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6E6FE6B27219EF4C,
        GROUP_NAME,
        "count_rust_sequential_d_6e6fe6b27219ef4c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6e6fe6b27219ef4c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6e6fe6b27219ef4c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6e6fe6b27219ef4c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6e6fe6b27219ef4c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6e6fe6b27219ef4c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6e6fe6b27219ef4c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6e6fe6b27219ef4c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6e6fe6b27219ef4c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6e6fe6b27219ef4c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6e6fe6b27219ef4c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6e6fe6b27219ef4c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6e6fe6b27219ef4c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6e6fe6b27219ef4c)]
    fn reference_6e6fe6b27219ef4c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6e6fe6b27219ef4c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e3236989b28ea4ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E3236989B28EA4BA,
        GROUP_NAME,
        "count_python_https_dev_azure_com_e3236989b28ea4ba"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e3236989b28ea4ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e3236989b28ea4ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e3236989b28ea4ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e3236989b28ea4ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e3236989b28ea4ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e3236989b28ea4ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e3236989b28ea4ba)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e3236989b28ea4ba)]
    #[bench::space_run(args = (8usize), setup = setup_native_e3236989b28ea4ba)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e3236989b28ea4ba)]
    #[bench::alternating(args = (10usize), setup = setup_native_e3236989b28ea4ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e3236989b28ea4ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e3236989b28ea4ba)]
    fn native_e3236989b28ea4ba(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e3236989b28ea4ba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e3236989b28ea4ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E3236989B28EA4BA,
        GROUP_NAME,
        "count_rust_https_dev_azure_com_e3236989b28ea4ba"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e3236989b28ea4ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e3236989b28ea4ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e3236989b28ea4ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e3236989b28ea4ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e3236989b28ea4ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e3236989b28ea4ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e3236989b28ea4ba)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e3236989b28ea4ba)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e3236989b28ea4ba)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e3236989b28ea4ba)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e3236989b28ea4ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e3236989b28ea4ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e3236989b28ea4ba)]
    fn rust_e3236989b28ea4ba(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e3236989b28ea4ba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e3236989b28ea4ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E3236989B28EA4BA,
        GROUP_NAME,
        "count_rust_https_dev_azure_com_e3236989b28ea4ba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e3236989b28ea4ba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e3236989b28ea4ba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e3236989b28ea4ba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e3236989b28ea4ba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e3236989b28ea4ba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e3236989b28ea4ba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e3236989b28ea4ba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e3236989b28ea4ba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e3236989b28ea4ba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e3236989b28ea4ba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e3236989b28ea4ba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e3236989b28ea4ba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e3236989b28ea4ba)]
    fn reference_e3236989b28ea4ba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e3236989b28ea4ba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b85f4c6bcd167302(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B85F4C6BCD167302,
        GROUP_NAME,
        "count_rust_pattern_b85f4c6bcd167302"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b85f4c6bcd167302)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b85f4c6bcd167302)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b85f4c6bcd167302)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b85f4c6bcd167302)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b85f4c6bcd167302)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b85f4c6bcd167302)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b85f4c6bcd167302)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b85f4c6bcd167302)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b85f4c6bcd167302)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b85f4c6bcd167302)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b85f4c6bcd167302)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b85f4c6bcd167302)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b85f4c6bcd167302)]
    fn rust_b85f4c6bcd167302(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b85f4c6bcd167302"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b85f4c6bcd167302(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B85F4C6BCD167302,
        GROUP_NAME,
        "count_rust_pattern_b85f4c6bcd167302"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b85f4c6bcd167302)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b85f4c6bcd167302)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b85f4c6bcd167302)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b85f4c6bcd167302)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b85f4c6bcd167302)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b85f4c6bcd167302)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b85f4c6bcd167302)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b85f4c6bcd167302)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b85f4c6bcd167302)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b85f4c6bcd167302)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b85f4c6bcd167302)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b85f4c6bcd167302)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b85f4c6bcd167302)]
    fn reference_b85f4c6bcd167302(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b85f4c6bcd167302"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aee046270f4866ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AEE046270F4866AD,
        GROUP_NAME,
        "count_python_d_d_f_aee046270f4866ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aee046270f4866ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aee046270f4866ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aee046270f4866ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aee046270f4866ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aee046270f4866ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aee046270f4866ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aee046270f4866ad)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aee046270f4866ad)]
    #[bench::space_run(args = (8usize), setup = setup_native_aee046270f4866ad)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aee046270f4866ad)]
    #[bench::alternating(args = (10usize), setup = setup_native_aee046270f4866ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aee046270f4866ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aee046270f4866ad)]
    fn native_aee046270f4866ad(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aee046270f4866ad"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aee046270f4866ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AEE046270F4866AD, GROUP_NAME, "count_rust_d_d_f_aee046270f4866ad")]
    #[bench::empty(args = (0usize), setup = setup_rust_aee046270f4866ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aee046270f4866ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aee046270f4866ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aee046270f4866ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aee046270f4866ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aee046270f4866ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aee046270f4866ad)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aee046270f4866ad)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aee046270f4866ad)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aee046270f4866ad)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aee046270f4866ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aee046270f4866ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aee046270f4866ad)]
    fn rust_aee046270f4866ad(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aee046270f4866ad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aee046270f4866ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AEE046270F4866AD,
        GROUP_NAME,
        "count_rust_d_d_f_aee046270f4866ad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aee046270f4866ad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aee046270f4866ad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aee046270f4866ad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aee046270f4866ad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aee046270f4866ad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aee046270f4866ad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aee046270f4866ad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aee046270f4866ad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aee046270f4866ad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aee046270f4866ad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aee046270f4866ad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aee046270f4866ad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aee046270f4866ad)]
    fn reference_aee046270f4866ad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aee046270f4866ad"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c484effc3ff681ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C484EFFC3FF681EF,
        GROUP_NAME,
        "count_python_model_layers_p_bid_c484effc3ff681ef"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c484effc3ff681ef)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c484effc3ff681ef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c484effc3ff681ef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c484effc3ff681ef)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c484effc3ff681ef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c484effc3ff681ef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c484effc3ff681ef)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c484effc3ff681ef)]
    #[bench::space_run(args = (8usize), setup = setup_native_c484effc3ff681ef)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c484effc3ff681ef)]
    #[bench::alternating(args = (10usize), setup = setup_native_c484effc3ff681ef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c484effc3ff681ef)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c484effc3ff681ef)]
    fn native_c484effc3ff681ef(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c484effc3ff681ef"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c484effc3ff681ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C484EFFC3FF681EF,
        GROUP_NAME,
        "count_rust_model_layers_p_bid_c484effc3ff681ef"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c484effc3ff681ef)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c484effc3ff681ef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c484effc3ff681ef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c484effc3ff681ef)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c484effc3ff681ef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c484effc3ff681ef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c484effc3ff681ef)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c484effc3ff681ef)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c484effc3ff681ef)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c484effc3ff681ef)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c484effc3ff681ef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c484effc3ff681ef)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c484effc3ff681ef)]
    fn rust_c484effc3ff681ef(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c484effc3ff681ef"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c484effc3ff681ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C484EFFC3FF681EF,
        GROUP_NAME,
        "count_rust_model_layers_p_bid_c484effc3ff681ef"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c484effc3ff681ef)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c484effc3ff681ef)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c484effc3ff681ef)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c484effc3ff681ef)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c484effc3ff681ef)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c484effc3ff681ef)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c484effc3ff681ef)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c484effc3ff681ef)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c484effc3ff681ef)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c484effc3ff681ef)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c484effc3ff681ef)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c484effc3ff681ef)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c484effc3ff681ef)]
    fn reference_c484effc3ff681ef(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c484effc3ff681ef"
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
                criterion::BenchmarkId::new(NATIVE_51242E644994E3C1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_51242e644994e3c1(regime);
                    bencher.iter(|| native_51242e644994e3c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_51242E644994E3C1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_51242e644994e3c1(regime);
                    bencher.iter(|| rust_51242e644994e3c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_51242E644994E3C1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_51242e644994e3c1(regime);
                    bencher.iter(|| reference_51242e644994e3c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5A9B1C8A4A3F66E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5a9b1c8a4a3f66e1(regime);
                    bencher.iter(|| native_5a9b1c8a4a3f66e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5A9B1C8A4A3F66E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5a9b1c8a4a3f66e1(regime);
                    bencher.iter(|| rust_5a9b1c8a4a3f66e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5A9B1C8A4A3F66E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5a9b1c8a4a3f66e1(regime);
                    bencher.iter(|| reference_5a9b1c8a4a3f66e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0145F600E7FE12E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0145f600e7fe12e9(regime);
                    bencher.iter(|| native_0145f600e7fe12e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0145F600E7FE12E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0145f600e7fe12e9(regime);
                    bencher.iter(|| rust_0145f600e7fe12e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0145F600E7FE12E9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0145f600e7fe12e9(regime);
                    bencher.iter(|| reference_0145f600e7fe12e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7F40E7DC575539F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7f40e7dc575539f2(regime);
                    bencher.iter(|| native_7f40e7dc575539f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7F40E7DC575539F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7f40e7dc575539f2(regime);
                    bencher.iter(|| rust_7f40e7dc575539f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7F40E7DC575539F2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7f40e7dc575539f2(regime);
                    bencher.iter(|| reference_7f40e7dc575539f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7AAECA647D03A615.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7aaeca647d03a615(regime);
                    bencher.iter(|| native_7aaeca647d03a615(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7AAECA647D03A615.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7aaeca647d03a615(regime);
                    bencher.iter(|| rust_7aaeca647d03a615(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7AAECA647D03A615.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7aaeca647d03a615(regime);
                    bencher.iter(|| reference_7aaeca647d03a615(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1406BEC0642423CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1406bec0642423cc(regime);
                    bencher.iter(|| native_1406bec0642423cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1406BEC0642423CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1406bec0642423cc(regime);
                    bencher.iter(|| rust_1406bec0642423cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1406BEC0642423CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1406bec0642423cc(regime);
                    bencher.iter(|| reference_1406bec0642423cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8684203DC18B47BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8684203dc18b47be(regime);
                    bencher.iter(|| native_8684203dc18b47be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8684203DC18B47BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8684203dc18b47be(regime);
                    bencher.iter(|| rust_8684203dc18b47be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8684203DC18B47BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8684203dc18b47be(regime);
                    bencher.iter(|| reference_8684203dc18b47be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4C6CC118AEFFD1DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4c6cc118aeffd1da(regime);
                    bencher.iter(|| rust_4c6cc118aeffd1da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4C6CC118AEFFD1DA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4c6cc118aeffd1da(regime);
                    bencher.iter(|| reference_4c6cc118aeffd1da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2AC5B11E85E8D7AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2ac5b11e85e8d7aa(regime);
                    bencher.iter(|| rust_2ac5b11e85e8d7aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2AC5B11E85E8D7AA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2ac5b11e85e8d7aa(regime);
                    bencher.iter(|| reference_2ac5b11e85e8d7aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6E8F0ECD715E38D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6e8f0ecd715e38d4(regime);
                    bencher.iter(|| rust_6e8f0ecd715e38d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6E8F0ECD715E38D4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6e8f0ecd715e38d4(regime);
                    bencher.iter(|| reference_6e8f0ecd715e38d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E40CE74B778A9E15.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e40ce74b778a9e15(regime);
                    bencher.iter(|| native_e40ce74b778a9e15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E40CE74B778A9E15.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e40ce74b778a9e15(regime);
                    bencher.iter(|| rust_e40ce74b778a9e15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E40CE74B778A9E15.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e40ce74b778a9e15(regime);
                    bencher.iter(|| reference_e40ce74b778a9e15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F466BAC8BB40C8EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f466bac8bb40c8ee(regime);
                    bencher.iter(|| native_f466bac8bb40c8ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F466BAC8BB40C8EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f466bac8bb40c8ee(regime);
                    bencher.iter(|| rust_f466bac8bb40c8ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F466BAC8BB40C8EE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f466bac8bb40c8ee(regime);
                    bencher.iter(|| reference_f466bac8bb40c8ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AEC1FF0E014CC3FD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aec1ff0e014cc3fd(regime);
                    bencher.iter(|| native_aec1ff0e014cc3fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AEC1FF0E014CC3FD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aec1ff0e014cc3fd(regime);
                    bencher.iter(|| rust_aec1ff0e014cc3fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AEC1FF0E014CC3FD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aec1ff0e014cc3fd(regime);
                    bencher.iter(|| reference_aec1ff0e014cc3fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FC8942D4C7EB7B6B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fc8942d4c7eb7b6b(regime);
                    bencher.iter(|| native_fc8942d4c7eb7b6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FC8942D4C7EB7B6B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fc8942d4c7eb7b6b(regime);
                    bencher.iter(|| rust_fc8942d4c7eb7b6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FC8942D4C7EB7B6B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fc8942d4c7eb7b6b(regime);
                    bencher.iter(|| reference_fc8942d4c7eb7b6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09DFDD5DBF6B1B22.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09dfdd5dbf6b1b22(regime);
                    bencher.iter(|| rust_09dfdd5dbf6b1b22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09DFDD5DBF6B1B22.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09dfdd5dbf6b1b22(regime);
                    bencher.iter(|| reference_09dfdd5dbf6b1b22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_173A3E71176564DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_173a3e71176564dc(regime);
                    bencher.iter(|| rust_173a3e71176564dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_173A3E71176564DC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_173a3e71176564dc(regime);
                    bencher.iter(|| reference_173a3e71176564dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D3F31E2F6165CACD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d3f31e2f6165cacd(regime);
                    bencher.iter(|| native_d3f31e2f6165cacd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D3F31E2F6165CACD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d3f31e2f6165cacd(regime);
                    bencher.iter(|| rust_d3f31e2f6165cacd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D3F31E2F6165CACD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d3f31e2f6165cacd(regime);
                    bencher.iter(|| reference_d3f31e2f6165cacd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_93B6B1579752CA56.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_93b6b1579752ca56(regime);
                    bencher.iter(|| native_93b6b1579752ca56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_93B6B1579752CA56.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_93b6b1579752ca56(regime);
                    bencher.iter(|| rust_93b6b1579752ca56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_93B6B1579752CA56.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_93b6b1579752ca56(regime);
                    bencher.iter(|| reference_93b6b1579752ca56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4A67379C67A3E808.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4a67379c67a3e808(regime);
                    bencher.iter(|| native_4a67379c67a3e808(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4A67379C67A3E808.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4a67379c67a3e808(regime);
                    bencher.iter(|| rust_4a67379c67a3e808(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4A67379C67A3E808.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4a67379c67a3e808(regime);
                    bencher.iter(|| reference_4a67379c67a3e808(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D965338D7B9B175E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d965338d7b9b175e(regime);
                    bencher.iter(|| rust_d965338d7b9b175e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D965338D7B9B175E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d965338d7b9b175e(regime);
                    bencher.iter(|| reference_d965338d7b9b175e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_44559A91300AC5A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_44559a91300ac5a0(regime);
                    bencher.iter(|| rust_44559a91300ac5a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_44559A91300AC5A0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_44559a91300ac5a0(regime);
                    bencher.iter(|| reference_44559a91300ac5a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_75373F8D741C95FE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_75373f8d741c95fe(regime);
                    bencher.iter(|| rust_75373f8d741c95fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_75373F8D741C95FE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_75373f8d741c95fe(regime);
                    bencher.iter(|| reference_75373f8d741c95fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F949D5CD82E42163.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f949d5cd82e42163(regime);
                    bencher.iter(|| native_f949d5cd82e42163(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F949D5CD82E42163.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f949d5cd82e42163(regime);
                    bencher.iter(|| rust_f949d5cd82e42163(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F949D5CD82E42163.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f949d5cd82e42163(regime);
                    bencher.iter(|| reference_f949d5cd82e42163(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2BFD8ADA7CFCBBDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2bfd8ada7cfcbbdf(regime);
                    bencher.iter(|| native_2bfd8ada7cfcbbdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2BFD8ADA7CFCBBDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2bfd8ada7cfcbbdf(regime);
                    bencher.iter(|| rust_2bfd8ada7cfcbbdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2BFD8ADA7CFCBBDF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2bfd8ada7cfcbbdf(regime);
                    bencher.iter(|| reference_2bfd8ada7cfcbbdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_189BC91A3C5FBA96.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_189bc91a3c5fba96(regime);
                    bencher.iter(|| native_189bc91a3c5fba96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_189BC91A3C5FBA96.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_189bc91a3c5fba96(regime);
                    bencher.iter(|| rust_189bc91a3c5fba96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_189BC91A3C5FBA96.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_189bc91a3c5fba96(regime);
                    bencher.iter(|| reference_189bc91a3c5fba96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6728C9E735A060F3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6728c9e735a060f3(regime);
                    bencher.iter(|| rust_6728c9e735a060f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6728C9E735A060F3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6728c9e735a060f3(regime);
                    bencher.iter(|| reference_6728c9e735a060f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_36D88AD456D6DC59.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_36d88ad456d6dc59(regime);
                    bencher.iter(|| native_36d88ad456d6dc59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_36D88AD456D6DC59.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_36d88ad456d6dc59(regime);
                    bencher.iter(|| rust_36d88ad456d6dc59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_36D88AD456D6DC59.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_36d88ad456d6dc59(regime);
                    bencher.iter(|| reference_36d88ad456d6dc59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6E6FE6B27219EF4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6e6fe6b27219ef4c(regime);
                    bencher.iter(|| native_6e6fe6b27219ef4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6E6FE6B27219EF4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6e6fe6b27219ef4c(regime);
                    bencher.iter(|| rust_6e6fe6b27219ef4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6E6FE6B27219EF4C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6e6fe6b27219ef4c(regime);
                    bencher.iter(|| reference_6e6fe6b27219ef4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E3236989B28EA4BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e3236989b28ea4ba(regime);
                    bencher.iter(|| native_e3236989b28ea4ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E3236989B28EA4BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e3236989b28ea4ba(regime);
                    bencher.iter(|| rust_e3236989b28ea4ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E3236989B28EA4BA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e3236989b28ea4ba(regime);
                    bencher.iter(|| reference_e3236989b28ea4ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B85F4C6BCD167302.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b85f4c6bcd167302(regime);
                    bencher.iter(|| rust_b85f4c6bcd167302(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B85F4C6BCD167302.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b85f4c6bcd167302(regime);
                    bencher.iter(|| reference_b85f4c6bcd167302(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AEE046270F4866AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aee046270f4866ad(regime);
                    bencher.iter(|| native_aee046270f4866ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AEE046270F4866AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aee046270f4866ad(regime);
                    bencher.iter(|| rust_aee046270f4866ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AEE046270F4866AD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aee046270f4866ad(regime);
                    bencher.iter(|| reference_aee046270f4866ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C484EFFC3FF681EF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c484effc3ff681ef(regime);
                    bencher.iter(|| native_c484effc3ff681ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C484EFFC3FF681EF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c484effc3ff681ef(regime);
                    bencher.iter(|| rust_c484effc3ff681ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C484EFFC3FF681EF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c484effc3ff681ef(regime);
                    bencher.iter(|| reference_c484effc3ff681ef(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_51242E644994E3C1 , RUST_51242E644994E3C1 , REFERENCE_51242E644994E3C1 , NATIVE_5A9B1C8A4A3F66E1 , RUST_5A9B1C8A4A3F66E1 , REFERENCE_5A9B1C8A4A3F66E1 , NATIVE_0145F600E7FE12E9 , RUST_0145F600E7FE12E9 , REFERENCE_0145F600E7FE12E9 , NATIVE_7F40E7DC575539F2 , RUST_7F40E7DC575539F2 , REFERENCE_7F40E7DC575539F2 , NATIVE_7AAECA647D03A615 , RUST_7AAECA647D03A615 , REFERENCE_7AAECA647D03A615 , NATIVE_1406BEC0642423CC , RUST_1406BEC0642423CC , REFERENCE_1406BEC0642423CC , NATIVE_8684203DC18B47BE , RUST_8684203DC18B47BE , REFERENCE_8684203DC18B47BE , RUST_4C6CC118AEFFD1DA , REFERENCE_4C6CC118AEFFD1DA , RUST_2AC5B11E85E8D7AA , REFERENCE_2AC5B11E85E8D7AA , RUST_6E8F0ECD715E38D4 , REFERENCE_6E8F0ECD715E38D4 , NATIVE_E40CE74B778A9E15 , RUST_E40CE74B778A9E15 , REFERENCE_E40CE74B778A9E15 , NATIVE_F466BAC8BB40C8EE , RUST_F466BAC8BB40C8EE , REFERENCE_F466BAC8BB40C8EE , NATIVE_AEC1FF0E014CC3FD , RUST_AEC1FF0E014CC3FD , REFERENCE_AEC1FF0E014CC3FD , NATIVE_FC8942D4C7EB7B6B , RUST_FC8942D4C7EB7B6B , REFERENCE_FC8942D4C7EB7B6B , RUST_09DFDD5DBF6B1B22 , REFERENCE_09DFDD5DBF6B1B22 , RUST_173A3E71176564DC , REFERENCE_173A3E71176564DC , NATIVE_D3F31E2F6165CACD , RUST_D3F31E2F6165CACD , REFERENCE_D3F31E2F6165CACD , NATIVE_93B6B1579752CA56 , RUST_93B6B1579752CA56 , REFERENCE_93B6B1579752CA56 , NATIVE_4A67379C67A3E808 , RUST_4A67379C67A3E808 , REFERENCE_4A67379C67A3E808 , RUST_D965338D7B9B175E , REFERENCE_D965338D7B9B175E , RUST_44559A91300AC5A0 , REFERENCE_44559A91300AC5A0 , RUST_75373F8D741C95FE , REFERENCE_75373F8D741C95FE , NATIVE_F949D5CD82E42163 , RUST_F949D5CD82E42163 , REFERENCE_F949D5CD82E42163 , NATIVE_2BFD8ADA7CFCBBDF , RUST_2BFD8ADA7CFCBBDF , REFERENCE_2BFD8ADA7CFCBBDF , NATIVE_189BC91A3C5FBA96 , RUST_189BC91A3C5FBA96 , REFERENCE_189BC91A3C5FBA96 , RUST_6728C9E735A060F3 , REFERENCE_6728C9E735A060F3 , NATIVE_36D88AD456D6DC59 , RUST_36D88AD456D6DC59 , REFERENCE_36D88AD456D6DC59 , NATIVE_6E6FE6B27219EF4C , RUST_6E6FE6B27219EF4C , REFERENCE_6E6FE6B27219EF4C , NATIVE_E3236989B28EA4BA , RUST_E3236989B28EA4BA , REFERENCE_E3236989B28EA4BA , RUST_B85F4C6BCD167302 , REFERENCE_B85F4C6BCD167302 , NATIVE_AEE046270F4866AD , RUST_AEE046270F4866AD , REFERENCE_AEE046270F4866AD , NATIVE_C484EFFC3FF681EF , RUST_C484EFFC3FF681EF , REFERENCE_C484EFFC3FF681EF] , } , } ,);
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
