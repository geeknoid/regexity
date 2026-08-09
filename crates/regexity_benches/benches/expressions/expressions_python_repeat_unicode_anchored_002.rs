//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_repeat_unicode_anchored_002";
regexity::regex!(Native0, "^(\\s*)List options\\s*$", dialect = Python);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^(\\s*)List options\\s*$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^( *)(.*)$", dialect = Python);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^( *)(.*)$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^[a-zA-Z][a-zA-Z\\d_]{2,}$", dialect = Python);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^[a-zA-Z][a-zA-Z\\d_]{2,}$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^[a-zA-Z][a-zA-Z\\d_]{2,4}$", dialect = Python);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^[a-zA-Z][a-zA-Z\\d_]{2,4}$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^[pb][\\da-z]{7}$", dialect = Python);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^[pb][\\da-z]{7}$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^[a-zA-Z_]\\w*$", dialect = Python);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^[a-zA-Z_]\\w*$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^[_a-zA-Z]\\w*$", dialect = Python);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^[_a-zA-Z]\\w*$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^[\"'].*[\"']$", dialect = Python);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^[\"'].*[\"']$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^(\\s|\\w)+:\\s*$", dialect = Python);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^(\\s|\\w)+:\\s*$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^[=\\-`:\\'\"~^_*+#<>]{2,}\\s*$", dialect = Python);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^[=\\-`:\\'\"~^_*+#<>]{2,}\\s*$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^[a-z]+_[A-Z0-9].*$", dialect = Python);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^[a-z]+_[A-Z0-9].*$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^\\s+(~?[_a-zA-Z][a-zA-Z0-9_.]*)\\s*.*?",
    dialect = Python
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^\\s+(~?[_a-zA-Z][a-zA-Z0-9_.]*)\\s*.*?",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^[\\w\\*\\.\\-/]+$", dialect = Python);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^[\\w\\*\\.\\-/]+$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^[\\w.-]+$", dialect = Python);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^[\\w.-]+$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^[\\w\\-\\.]+$", dialect = Python);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^[\\w\\-\\.]+$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^[()\\w .:,;!?-]+$", dialect = Python);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^[()\\w .:,;!?-]+$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^[a-zA-Z\\d_-]+$", dialect = Python);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^[a-zA-Z\\d_-]+$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^[\\w\\-\\\\\\.\\[\\]/_~!%^:]+$",
    dialect = Python
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^[\\w\\-\\\\\\.\\[\\]/_~!%^:]+$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^\\s+[$:]", dialect = Python);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^\\s+[$:]", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^\\w+\\s+\\w+\\s*=\\s*\\{$", dialect = Python);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^\\w+\\s+\\w+\\s*=\\s*\\{$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^[\\w|\\s.]+\\(([^)]*)\\).*", dialect = Python);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^[\\w|\\s.]+\\(([^)]*)\\).*", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^\\w+\\.\\w+$", dialect = Python);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^\\w+\\.\\w+$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^\\s{2,}-\\s+\\*\\*([^*]+)\\*\\*\\s*[:\\u2014\\-]\\s*(.+)$",
    dialect = Python
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^\\s{2,}-\\s+\\*\\*([^*]+)\\*\\*\\s*[:\\u2014\\-]\\s*(.+)$",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^[^@\\s]+@[^@\\s]+\\.[^@\\s]+$", dialect = Python);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^[^@\\s]+@[^@\\s]+\\.[^@\\s]+$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^\\s+:template:\\s*(.*?)\\s*$", dialect = Python);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^\\s+:template:\\s*(.*?)\\s*$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^\\s+:toctree:\\s*(.*?)\\s*$", dialect = Python);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^\\s+:toctree:\\s*(.*?)\\s*$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^\\s+:recursive:\\s*$", dialect = Python);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^\\s+:recursive:\\s*$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^\\s+\\.\\.\\.\\s?(\\s*.*)", dialect = Python);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^\\s+\\.\\.\\.\\s?(\\s*.*)", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "^\\d+\\.\\s(?P<source_name>.+)\\s\\[.*\\]",
    dialect = Python
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "^\\d+\\.\\s(?P<source_name>.+)\\s\\[.*\\]",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "^=+\\s*([a-zA-Z0-9_\\-]+)\\s*=+",
    dialect = Python
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^=+\\s*([a-zA-Z0-9_\\-]+)\\s*=+", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^\\d{6}$", dialect = Python);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^\\d{6}$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^\\d{1,5}$", dialect = Python);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^\\d{1,5}$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 10043usize,
        id: "89c73240f6e77bea",
        pattern: "^(\\s*)List options\\s*$",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/models/auto/configuration_auto.py#L259",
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
        index: 8729usize,
        id: "09566f177cdf854d",
        pattern: "^( *)(.*)$",
        engine: "Python re",
        url: "https://github.com/Textualize/rich/blob/9d8f9a372cc5916fd4781fec207ced7ddac2f08f/rich/text.py#L1277",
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
        index: 14921usize,
        id: "ce29447bb79cd63c",
        pattern: "^[a-zA-Z][a-zA-Z\\d_]{2,}$",
        engine: "Python re",
        url: "https://github.com/firebreath/FireBreath/blob/d79534ef5a91d78debd7b102a640ff7857750e48/fbgen/gen_templates.py#L75",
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
        index: 14922usize,
        id: "0f5d9b37f0a72862",
        pattern: "^[a-zA-Z][a-zA-Z\\d_]{2,4}$",
        engine: "Python re",
        url: "https://github.com/firebreath/FireBreath/blob/d79534ef5a91d78debd7b102a640ff7857750e48/fbgen/gen_templates.py#L80",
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
        index: 11679usize,
        id: "e042a28de01772cc",
        pattern: "^[pb][\\da-z]{7}$",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/bbc.py#L515",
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
        index: 11610usize,
        id: "75a58d9e2031ab71",
        pattern: "^[a-zA-Z_]\\w*$",
        engine: "Python re",
        url: "https://github.com/google/python-fire/blob/716bbc23d7eca949fdb682172283c8d18f742cb6/fire/docstrings.py#L318",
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
        index: 11419usize,
        id: "c759477a129e67ed",
        pattern: "^[_a-zA-Z]\\w*$",
        engine: "Python re",
        url: "https://github.com/scrapy/scrapy/blob/eb778e639bef8a497264201f41bc61d014296820/scrapy/commands/startproject.py#L50",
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
        index: 10935usize,
        id: "def7a88b83b10fd7",
        pattern: "^[\"'].*[\"']$",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/orm/util.py#L2330",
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
        index: 10067usize,
        id: "95d64dc6907661ac",
        pattern: "^(\\s|\\w)+:\\s*$",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/ext/napoleon/docstring.py#L28",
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
        index: 11139usize,
        id: "2aa2fd1dc4dc8436",
        pattern: "^[=\\-`:\\'\"~^_*+#<>]{2,}\\s*$",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/ext/napoleon/docstring.py#L30",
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
        index: 11624usize,
        id: "4df7ceb4afd4f76f",
        pattern: "^[a-z]+_[A-Z0-9].*$",
        engine: "Python re",
        url: "https://github.com/django/django/blob/0b40210e4808937a7c0922e8b7502bff4752faa3/django/core/management/commands/makemessages.py#L43",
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
        index: 12263usize,
        id: "96d5268ed10cd6e3",
        pattern: "^\\s+(~?[_a-zA-Z][a-zA-Z0-9_.]*)\\s*.*?",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/ext/autosummary/generate.py#L798",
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
        index: 15388usize,
        id: "1132ea83ec613c03",
        pattern: "^[\\w\\*\\.\\-/]+$",
        engine: "Python re",
        url: "https://github.com/ROCm/rocm-libraries/blob/1d9975b31d6cccab497012df51d61ca4a5136b5a/shared/ctest/parse_test_categories.py#L174",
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
        index: 11293usize,
        id: "29ed3a9aaafffa16",
        pattern: "^[\\w.-]+$",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/cache.py#L25",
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
        index: 15387usize,
        id: "45ef39acafcf91b6",
        pattern: "^[\\w\\-\\.]+$",
        engine: "Python re",
        url: "https://github.com/ROCm/rocm-libraries/blob/1d9975b31d6cccab497012df51d61ca4a5136b5a/shared/ctest/parse_test_categories.py#L173",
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
        index: 14919usize,
        id: "a27e8864c7bfc63c",
        pattern: "^[()\\w .:,;!?-]+$",
        engine: "Python re",
        url: "https://github.com/firebreath/FireBreath/blob/d79534ef5a91d78debd7b102a640ff7857750e48/fbgen/gen_templates.py#L57",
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
        index: 11549usize,
        id: "ed88cd3bf9e46252",
        pattern: "^[a-zA-Z\\d_-]+$",
        engine: "Python re",
        url: "https://github.com/python-poetry/poetry/blob/5370f1397073fb885f2ad80816d03fc07c81c978/src/poetry/config/config.py#L138",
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
        index: 11298usize,
        id: "f63502f4ff29f256",
        pattern: "^[\\w\\-\\\\\\.\\[\\]/_~!%^:]+$",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/_internal/_powershell/_script.py#L16",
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
        index: 12271usize,
        id: "ec9790cb5214a597",
        pattern: "^\\s+[$:]",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/tools/format_docs_code.py#L146",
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
        index: 14971usize,
        id: "ac57c26d63d2331d",
        pattern: "^\\w+\\s+\\w+\\s*=\\s*\\{$",
        engine: "Python re",
        url: "https://github.com/OpenIPC/ipctool/blob/697f1adc10981b780c557f91cc04112e88cd8a7f/tools/trace_segment.py#L38",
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
        index: 11305usize,
        id: "254c499900fab967",
        pattern: "^[\\w|\\s.]+\\(([^)]*)\\).*",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/core/completer.py#L2122",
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
        index: 12311usize,
        id: "6930d4f8df2ffd29",
        pattern: "^\\w+\\.\\w+$",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/core/magics/config.py#L27",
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
        index: 15168usize,
        id: "cefd4d990512acc0",
        pattern: "^\\s{2,}-\\s+\\*\\*([^*]+)\\*\\*\\s*[:\\u2014\\-]\\s*(.+)$",
        engine: "Python re",
        url: "https://github.com/intel-retail/voice-enabled-interactions/blob/c6c7309d634c4af36f3701c7e8bc960bdfe79d04/smart-kiosk-assistant/rag-service/scripts/generate_sample_qna.py#L561",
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
        index: 15158usize,
        id: "d8fa10506237f933",
        pattern: "^[^@\\s]+@[^@\\s]+\\.[^@\\s]+$",
        engine: "Python re",
        url: "https://github.com/Google-Developer-Group-Qassim-Unversity/score-leaderboard-Admin-app/blob/758b34577caa9f5655d0f09db682ba03958206a2/Backend/app/routers/submissions.py#L136",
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
        index: 12267usize,
        id: "087f8335e80da067",
        pattern: "^\\s+:template:\\s*(.*?)\\s*$",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/ext/autosummary/generate.py#L801",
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
        index: 12268usize,
        id: "0e8aa7093f4f89cd",
        pattern: "^\\s+:toctree:\\s*(.*?)\\s*$",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/ext/autosummary/generate.py#L800",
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
        index: 12266usize,
        id: "0f0e4bdddbd82bd8",
        pattern: "^\\s+:recursive:\\s*$",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/ext/autosummary/generate.py#L799",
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
        index: 12272usize,
        id: "7a4aa8271e483399",
        pattern: "^\\s+\\.\\.\\.\\s?(\\s*.*)",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/tools/format_docs_code.py#L137",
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
        index: 11983usize,
        id: "c3a15223eecef28e",
        pattern: "^\\d+\\.\\s(?P<source_name>.+)\\s\\[.*\\]",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/customizations/codeartifact/login.py#L277",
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
        index: 14970usize,
        id: "6692b023b0bf8193",
        pattern: "^=+\\s*([a-zA-Z0-9_\\-]+)\\s*=+",
        engine: "Python re",
        url: "https://github.com/OpenIPC/ipctool/blob/697f1adc10981b780c557f91cc04112e88cd8a7f/tools/trace_segment.py#L33",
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
        index: 15129usize,
        id: "77c864695b6561e9",
        pattern: "^\\d{6}$",
        engine: "Python re",
        url: "https://github.com/kendev93/easy-tdx-selector/blob/e8e49fa30fca619e497bf2ba1f0526b790a217f5/selector_app/adapters/easy_tdx_adapter.py#L29",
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
        index: 15092usize,
        id: "9d45af18e86cef43",
        pattern: "^\\d{1,5}$",
        engine: "Python re",
        url: "https://github.com/CedricRiedel/Odysseus1/blob/051751adcda2f5177e11ba18b32965f67933c712/routes/cookbook_helpers.py#L28",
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
    fn setup_native_89c73240f6e77bea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_89C73240F6E77BEA,
        GROUP_NAME,
        "count_python_s_list_options_s_89c73240f6e77bea"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_89c73240f6e77bea)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_89c73240f6e77bea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_89c73240f6e77bea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_89c73240f6e77bea)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_89c73240f6e77bea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_89c73240f6e77bea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_89c73240f6e77bea)]
    #[bench::zero_run(args = (7usize), setup = setup_native_89c73240f6e77bea)]
    #[bench::space_run(args = (8usize), setup = setup_native_89c73240f6e77bea)]
    #[bench::newline_run(args = (9usize), setup = setup_native_89c73240f6e77bea)]
    #[bench::alternating(args = (10usize), setup = setup_native_89c73240f6e77bea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_89c73240f6e77bea)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_89c73240f6e77bea)]
    fn native_89c73240f6e77bea(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_89c73240f6e77bea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_89c73240f6e77bea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_89C73240F6E77BEA,
        GROUP_NAME,
        "count_rust_s_list_options_s_89c73240f6e77bea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_89c73240f6e77bea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_89c73240f6e77bea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_89c73240f6e77bea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_89c73240f6e77bea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_89c73240f6e77bea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_89c73240f6e77bea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_89c73240f6e77bea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_89c73240f6e77bea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_89c73240f6e77bea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_89c73240f6e77bea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_89c73240f6e77bea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_89c73240f6e77bea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_89c73240f6e77bea)]
    fn rust_89c73240f6e77bea(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_89c73240f6e77bea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_89c73240f6e77bea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_89C73240F6E77BEA,
        GROUP_NAME,
        "count_rust_s_list_options_s_89c73240f6e77bea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_89c73240f6e77bea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_89c73240f6e77bea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_89c73240f6e77bea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_89c73240f6e77bea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_89c73240f6e77bea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_89c73240f6e77bea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_89c73240f6e77bea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_89c73240f6e77bea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_89c73240f6e77bea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_89c73240f6e77bea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_89c73240f6e77bea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_89c73240f6e77bea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_89c73240f6e77bea)]
    fn reference_89c73240f6e77bea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_89c73240f6e77bea"
        );
        std::hint::black_box(result)
    }
    fn setup_native_09566f177cdf854d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_09566F177CDF854D,
        GROUP_NAME,
        "count_python_pattern_09566f177cdf854d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_09566f177cdf854d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_09566f177cdf854d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_09566f177cdf854d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_09566f177cdf854d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_09566f177cdf854d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_09566f177cdf854d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_09566f177cdf854d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_09566f177cdf854d)]
    #[bench::space_run(args = (8usize), setup = setup_native_09566f177cdf854d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_09566f177cdf854d)]
    #[bench::alternating(args = (10usize), setup = setup_native_09566f177cdf854d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_09566f177cdf854d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_09566f177cdf854d)]
    fn native_09566f177cdf854d(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_09566f177cdf854d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09566f177cdf854d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_09566F177CDF854D,
        GROUP_NAME,
        "count_rust_pattern_09566f177cdf854d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_09566f177cdf854d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09566f177cdf854d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09566f177cdf854d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09566f177cdf854d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09566f177cdf854d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09566f177cdf854d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09566f177cdf854d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09566f177cdf854d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09566f177cdf854d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09566f177cdf854d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09566f177cdf854d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09566f177cdf854d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09566f177cdf854d)]
    fn rust_09566f177cdf854d(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09566f177cdf854d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09566f177cdf854d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09566F177CDF854D,
        GROUP_NAME,
        "count_rust_pattern_09566f177cdf854d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09566f177cdf854d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09566f177cdf854d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09566f177cdf854d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09566f177cdf854d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09566f177cdf854d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09566f177cdf854d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09566f177cdf854d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09566f177cdf854d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09566f177cdf854d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09566f177cdf854d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09566f177cdf854d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09566f177cdf854d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09566f177cdf854d)]
    fn reference_09566f177cdf854d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09566f177cdf854d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ce29447bb79cd63c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CE29447BB79CD63C,
        GROUP_NAME,
        "count_python_a_za_z_a_ce29447bb79cd63c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ce29447bb79cd63c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ce29447bb79cd63c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ce29447bb79cd63c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ce29447bb79cd63c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ce29447bb79cd63c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ce29447bb79cd63c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ce29447bb79cd63c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ce29447bb79cd63c)]
    #[bench::space_run(args = (8usize), setup = setup_native_ce29447bb79cd63c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ce29447bb79cd63c)]
    #[bench::alternating(args = (10usize), setup = setup_native_ce29447bb79cd63c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ce29447bb79cd63c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ce29447bb79cd63c)]
    fn native_ce29447bb79cd63c(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ce29447bb79cd63c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ce29447bb79cd63c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CE29447BB79CD63C,
        GROUP_NAME,
        "count_rust_a_za_z_a_ce29447bb79cd63c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ce29447bb79cd63c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ce29447bb79cd63c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ce29447bb79cd63c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ce29447bb79cd63c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ce29447bb79cd63c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ce29447bb79cd63c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ce29447bb79cd63c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ce29447bb79cd63c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ce29447bb79cd63c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ce29447bb79cd63c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ce29447bb79cd63c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ce29447bb79cd63c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ce29447bb79cd63c)]
    fn rust_ce29447bb79cd63c(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ce29447bb79cd63c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ce29447bb79cd63c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CE29447BB79CD63C,
        GROUP_NAME,
        "count_rust_a_za_z_a_ce29447bb79cd63c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ce29447bb79cd63c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ce29447bb79cd63c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ce29447bb79cd63c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ce29447bb79cd63c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ce29447bb79cd63c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ce29447bb79cd63c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ce29447bb79cd63c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ce29447bb79cd63c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ce29447bb79cd63c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ce29447bb79cd63c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ce29447bb79cd63c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ce29447bb79cd63c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ce29447bb79cd63c)]
    fn reference_ce29447bb79cd63c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ce29447bb79cd63c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0f5d9b37f0a72862(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0F5D9B37F0A72862,
        GROUP_NAME,
        "count_python_a_za_z_a_0f5d9b37f0a72862"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0f5d9b37f0a72862)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0f5d9b37f0a72862)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0f5d9b37f0a72862)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0f5d9b37f0a72862)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0f5d9b37f0a72862)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0f5d9b37f0a72862)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0f5d9b37f0a72862)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0f5d9b37f0a72862)]
    #[bench::space_run(args = (8usize), setup = setup_native_0f5d9b37f0a72862)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0f5d9b37f0a72862)]
    #[bench::alternating(args = (10usize), setup = setup_native_0f5d9b37f0a72862)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0f5d9b37f0a72862)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0f5d9b37f0a72862)]
    fn native_0f5d9b37f0a72862(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0f5d9b37f0a72862"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0f5d9b37f0a72862(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0F5D9B37F0A72862,
        GROUP_NAME,
        "count_rust_a_za_z_a_0f5d9b37f0a72862"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0f5d9b37f0a72862)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0f5d9b37f0a72862)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0f5d9b37f0a72862)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0f5d9b37f0a72862)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0f5d9b37f0a72862)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0f5d9b37f0a72862)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0f5d9b37f0a72862)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0f5d9b37f0a72862)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0f5d9b37f0a72862)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0f5d9b37f0a72862)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0f5d9b37f0a72862)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0f5d9b37f0a72862)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0f5d9b37f0a72862)]
    fn rust_0f5d9b37f0a72862(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0f5d9b37f0a72862"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f5d9b37f0a72862(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F5D9B37F0A72862,
        GROUP_NAME,
        "count_rust_a_za_z_a_0f5d9b37f0a72862"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f5d9b37f0a72862)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f5d9b37f0a72862)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f5d9b37f0a72862)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f5d9b37f0a72862)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f5d9b37f0a72862)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f5d9b37f0a72862)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f5d9b37f0a72862)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f5d9b37f0a72862)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f5d9b37f0a72862)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f5d9b37f0a72862)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f5d9b37f0a72862)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f5d9b37f0a72862)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f5d9b37f0a72862)]
    fn reference_0f5d9b37f0a72862(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f5d9b37f0a72862"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e042a28de01772cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E042A28DE01772CC,
        GROUP_NAME,
        "count_python_pb_da_z_7_e042a28de01772cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e042a28de01772cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e042a28de01772cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e042a28de01772cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e042a28de01772cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e042a28de01772cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e042a28de01772cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e042a28de01772cc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e042a28de01772cc)]
    #[bench::space_run(args = (8usize), setup = setup_native_e042a28de01772cc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e042a28de01772cc)]
    #[bench::alternating(args = (10usize), setup = setup_native_e042a28de01772cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e042a28de01772cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e042a28de01772cc)]
    fn native_e042a28de01772cc(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e042a28de01772cc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e042a28de01772cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E042A28DE01772CC,
        GROUP_NAME,
        "count_rust_pb_da_z_7_e042a28de01772cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e042a28de01772cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e042a28de01772cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e042a28de01772cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e042a28de01772cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e042a28de01772cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e042a28de01772cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e042a28de01772cc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e042a28de01772cc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e042a28de01772cc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e042a28de01772cc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e042a28de01772cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e042a28de01772cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e042a28de01772cc)]
    fn rust_e042a28de01772cc(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e042a28de01772cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e042a28de01772cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E042A28DE01772CC,
        GROUP_NAME,
        "count_rust_pb_da_z_7_e042a28de01772cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e042a28de01772cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e042a28de01772cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e042a28de01772cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e042a28de01772cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e042a28de01772cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e042a28de01772cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e042a28de01772cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e042a28de01772cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e042a28de01772cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e042a28de01772cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e042a28de01772cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e042a28de01772cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e042a28de01772cc)]
    fn reference_e042a28de01772cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e042a28de01772cc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_75a58d9e2031ab71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_75A58D9E2031AB71,
        GROUP_NAME,
        "count_python_a_za_z_w_75a58d9e2031ab71"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_75a58d9e2031ab71)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_75a58d9e2031ab71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_75a58d9e2031ab71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_75a58d9e2031ab71)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_75a58d9e2031ab71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_75a58d9e2031ab71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_75a58d9e2031ab71)]
    #[bench::zero_run(args = (7usize), setup = setup_native_75a58d9e2031ab71)]
    #[bench::space_run(args = (8usize), setup = setup_native_75a58d9e2031ab71)]
    #[bench::newline_run(args = (9usize), setup = setup_native_75a58d9e2031ab71)]
    #[bench::alternating(args = (10usize), setup = setup_native_75a58d9e2031ab71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_75a58d9e2031ab71)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_75a58d9e2031ab71)]
    fn native_75a58d9e2031ab71(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_75a58d9e2031ab71"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_75a58d9e2031ab71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_75A58D9E2031AB71,
        GROUP_NAME,
        "count_rust_a_za_z_w_75a58d9e2031ab71"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_75a58d9e2031ab71)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_75a58d9e2031ab71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_75a58d9e2031ab71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_75a58d9e2031ab71)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_75a58d9e2031ab71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_75a58d9e2031ab71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_75a58d9e2031ab71)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_75a58d9e2031ab71)]
    #[bench::space_run(args = (8usize), setup = setup_rust_75a58d9e2031ab71)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_75a58d9e2031ab71)]
    #[bench::alternating(args = (10usize), setup = setup_rust_75a58d9e2031ab71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_75a58d9e2031ab71)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_75a58d9e2031ab71)]
    fn rust_75a58d9e2031ab71(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_75a58d9e2031ab71"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_75a58d9e2031ab71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_75A58D9E2031AB71,
        GROUP_NAME,
        "count_rust_a_za_z_w_75a58d9e2031ab71"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_75a58d9e2031ab71)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_75a58d9e2031ab71)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_75a58d9e2031ab71)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_75a58d9e2031ab71)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_75a58d9e2031ab71)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_75a58d9e2031ab71)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_75a58d9e2031ab71)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_75a58d9e2031ab71)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_75a58d9e2031ab71)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_75a58d9e2031ab71)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_75a58d9e2031ab71)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_75a58d9e2031ab71)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_75a58d9e2031ab71)]
    fn reference_75a58d9e2031ab71(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_75a58d9e2031ab71"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c759477a129e67ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C759477A129E67ED,
        GROUP_NAME,
        "count_python_a_za_z_w_c759477a129e67ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c759477a129e67ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c759477a129e67ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c759477a129e67ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c759477a129e67ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c759477a129e67ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c759477a129e67ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c759477a129e67ed)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c759477a129e67ed)]
    #[bench::space_run(args = (8usize), setup = setup_native_c759477a129e67ed)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c759477a129e67ed)]
    #[bench::alternating(args = (10usize), setup = setup_native_c759477a129e67ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c759477a129e67ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c759477a129e67ed)]
    fn native_c759477a129e67ed(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c759477a129e67ed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c759477a129e67ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C759477A129E67ED,
        GROUP_NAME,
        "count_rust_a_za_z_w_c759477a129e67ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c759477a129e67ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c759477a129e67ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c759477a129e67ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c759477a129e67ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c759477a129e67ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c759477a129e67ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c759477a129e67ed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c759477a129e67ed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c759477a129e67ed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c759477a129e67ed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c759477a129e67ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c759477a129e67ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c759477a129e67ed)]
    fn rust_c759477a129e67ed(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c759477a129e67ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c759477a129e67ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C759477A129E67ED,
        GROUP_NAME,
        "count_rust_a_za_z_w_c759477a129e67ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c759477a129e67ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c759477a129e67ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c759477a129e67ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c759477a129e67ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c759477a129e67ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c759477a129e67ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c759477a129e67ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c759477a129e67ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c759477a129e67ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c759477a129e67ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c759477a129e67ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c759477a129e67ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c759477a129e67ed)]
    fn reference_c759477a129e67ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c759477a129e67ed"
        );
        std::hint::black_box(result)
    }
    fn setup_native_def7a88b83b10fd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DEF7A88B83B10FD7,
        GROUP_NAME,
        "count_python_pattern_def7a88b83b10fd7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_def7a88b83b10fd7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_def7a88b83b10fd7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_def7a88b83b10fd7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_def7a88b83b10fd7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_def7a88b83b10fd7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_def7a88b83b10fd7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_def7a88b83b10fd7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_def7a88b83b10fd7)]
    #[bench::space_run(args = (8usize), setup = setup_native_def7a88b83b10fd7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_def7a88b83b10fd7)]
    #[bench::alternating(args = (10usize), setup = setup_native_def7a88b83b10fd7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_def7a88b83b10fd7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_def7a88b83b10fd7)]
    fn native_def7a88b83b10fd7(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_def7a88b83b10fd7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_def7a88b83b10fd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DEF7A88B83B10FD7,
        GROUP_NAME,
        "count_rust_pattern_def7a88b83b10fd7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_def7a88b83b10fd7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_def7a88b83b10fd7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_def7a88b83b10fd7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_def7a88b83b10fd7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_def7a88b83b10fd7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_def7a88b83b10fd7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_def7a88b83b10fd7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_def7a88b83b10fd7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_def7a88b83b10fd7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_def7a88b83b10fd7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_def7a88b83b10fd7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_def7a88b83b10fd7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_def7a88b83b10fd7)]
    fn rust_def7a88b83b10fd7(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_def7a88b83b10fd7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_def7a88b83b10fd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DEF7A88B83B10FD7,
        GROUP_NAME,
        "count_rust_pattern_def7a88b83b10fd7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_def7a88b83b10fd7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_def7a88b83b10fd7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_def7a88b83b10fd7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_def7a88b83b10fd7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_def7a88b83b10fd7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_def7a88b83b10fd7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_def7a88b83b10fd7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_def7a88b83b10fd7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_def7a88b83b10fd7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_def7a88b83b10fd7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_def7a88b83b10fd7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_def7a88b83b10fd7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_def7a88b83b10fd7)]
    fn reference_def7a88b83b10fd7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_def7a88b83b10fd7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_95d64dc6907661ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_95D64DC6907661AC,
        GROUP_NAME,
        "count_python_s_w_s_95d64dc6907661ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_95d64dc6907661ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_95d64dc6907661ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_95d64dc6907661ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_95d64dc6907661ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_95d64dc6907661ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_95d64dc6907661ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_95d64dc6907661ac)]
    #[bench::zero_run(args = (7usize), setup = setup_native_95d64dc6907661ac)]
    #[bench::space_run(args = (8usize), setup = setup_native_95d64dc6907661ac)]
    #[bench::newline_run(args = (9usize), setup = setup_native_95d64dc6907661ac)]
    #[bench::alternating(args = (10usize), setup = setup_native_95d64dc6907661ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_95d64dc6907661ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_95d64dc6907661ac)]
    fn native_95d64dc6907661ac(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_95d64dc6907661ac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_95d64dc6907661ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_95D64DC6907661AC, GROUP_NAME, "count_rust_s_w_s_95d64dc6907661ac")]
    #[bench::empty(args = (0usize), setup = setup_rust_95d64dc6907661ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_95d64dc6907661ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_95d64dc6907661ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_95d64dc6907661ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_95d64dc6907661ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_95d64dc6907661ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_95d64dc6907661ac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_95d64dc6907661ac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_95d64dc6907661ac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_95d64dc6907661ac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_95d64dc6907661ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_95d64dc6907661ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_95d64dc6907661ac)]
    fn rust_95d64dc6907661ac(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_95d64dc6907661ac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_95d64dc6907661ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_95D64DC6907661AC,
        GROUP_NAME,
        "count_rust_s_w_s_95d64dc6907661ac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_95d64dc6907661ac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_95d64dc6907661ac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_95d64dc6907661ac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_95d64dc6907661ac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_95d64dc6907661ac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_95d64dc6907661ac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_95d64dc6907661ac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_95d64dc6907661ac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_95d64dc6907661ac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_95d64dc6907661ac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_95d64dc6907661ac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_95d64dc6907661ac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_95d64dc6907661ac)]
    fn reference_95d64dc6907661ac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_95d64dc6907661ac"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2aa2fd1dc4dc8436(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2AA2FD1DC4DC8436,
        GROUP_NAME,
        "count_python_2_s_2aa2fd1dc4dc8436"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2aa2fd1dc4dc8436)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2aa2fd1dc4dc8436)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2aa2fd1dc4dc8436)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2aa2fd1dc4dc8436)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2aa2fd1dc4dc8436)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2aa2fd1dc4dc8436)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2aa2fd1dc4dc8436)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2aa2fd1dc4dc8436)]
    #[bench::space_run(args = (8usize), setup = setup_native_2aa2fd1dc4dc8436)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2aa2fd1dc4dc8436)]
    #[bench::alternating(args = (10usize), setup = setup_native_2aa2fd1dc4dc8436)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2aa2fd1dc4dc8436)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2aa2fd1dc4dc8436)]
    fn native_2aa2fd1dc4dc8436(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2aa2fd1dc4dc8436"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2aa2fd1dc4dc8436(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2AA2FD1DC4DC8436, GROUP_NAME, "count_rust_2_s_2aa2fd1dc4dc8436")]
    #[bench::empty(args = (0usize), setup = setup_rust_2aa2fd1dc4dc8436)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2aa2fd1dc4dc8436)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2aa2fd1dc4dc8436)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2aa2fd1dc4dc8436)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2aa2fd1dc4dc8436)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2aa2fd1dc4dc8436)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2aa2fd1dc4dc8436)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2aa2fd1dc4dc8436)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2aa2fd1dc4dc8436)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2aa2fd1dc4dc8436)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2aa2fd1dc4dc8436)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2aa2fd1dc4dc8436)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2aa2fd1dc4dc8436)]
    fn rust_2aa2fd1dc4dc8436(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2aa2fd1dc4dc8436"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2aa2fd1dc4dc8436(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2AA2FD1DC4DC8436,
        GROUP_NAME,
        "count_rust_2_s_2aa2fd1dc4dc8436"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2aa2fd1dc4dc8436)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2aa2fd1dc4dc8436)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2aa2fd1dc4dc8436)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2aa2fd1dc4dc8436)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2aa2fd1dc4dc8436)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2aa2fd1dc4dc8436)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2aa2fd1dc4dc8436)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2aa2fd1dc4dc8436)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2aa2fd1dc4dc8436)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2aa2fd1dc4dc8436)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2aa2fd1dc4dc8436)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2aa2fd1dc4dc8436)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2aa2fd1dc4dc8436)]
    fn reference_2aa2fd1dc4dc8436(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2aa2fd1dc4dc8436"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4df7ceb4afd4f76f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4DF7CEB4AFD4F76F,
        GROUP_NAME,
        "count_python_a_z_a_z0_4df7ceb4afd4f76f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4df7ceb4afd4f76f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4df7ceb4afd4f76f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4df7ceb4afd4f76f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4df7ceb4afd4f76f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4df7ceb4afd4f76f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4df7ceb4afd4f76f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4df7ceb4afd4f76f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4df7ceb4afd4f76f)]
    #[bench::space_run(args = (8usize), setup = setup_native_4df7ceb4afd4f76f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4df7ceb4afd4f76f)]
    #[bench::alternating(args = (10usize), setup = setup_native_4df7ceb4afd4f76f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4df7ceb4afd4f76f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4df7ceb4afd4f76f)]
    fn native_4df7ceb4afd4f76f(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4df7ceb4afd4f76f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4df7ceb4afd4f76f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4DF7CEB4AFD4F76F,
        GROUP_NAME,
        "count_rust_a_z_a_z0_4df7ceb4afd4f76f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4df7ceb4afd4f76f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4df7ceb4afd4f76f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4df7ceb4afd4f76f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4df7ceb4afd4f76f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4df7ceb4afd4f76f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4df7ceb4afd4f76f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4df7ceb4afd4f76f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4df7ceb4afd4f76f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4df7ceb4afd4f76f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4df7ceb4afd4f76f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4df7ceb4afd4f76f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4df7ceb4afd4f76f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4df7ceb4afd4f76f)]
    fn rust_4df7ceb4afd4f76f(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4df7ceb4afd4f76f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4df7ceb4afd4f76f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4DF7CEB4AFD4F76F,
        GROUP_NAME,
        "count_rust_a_z_a_z0_4df7ceb4afd4f76f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4df7ceb4afd4f76f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4df7ceb4afd4f76f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4df7ceb4afd4f76f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4df7ceb4afd4f76f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4df7ceb4afd4f76f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4df7ceb4afd4f76f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4df7ceb4afd4f76f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4df7ceb4afd4f76f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4df7ceb4afd4f76f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4df7ceb4afd4f76f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4df7ceb4afd4f76f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4df7ceb4afd4f76f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4df7ceb4afd4f76f)]
    fn reference_4df7ceb4afd4f76f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4df7ceb4afd4f76f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_96d5268ed10cd6e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_96D5268ED10CD6E3,
        GROUP_NAME,
        "count_python_s_a_za_z_96d5268ed10cd6e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_96d5268ed10cd6e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_96d5268ed10cd6e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_96d5268ed10cd6e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_96d5268ed10cd6e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_96d5268ed10cd6e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_96d5268ed10cd6e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_96d5268ed10cd6e3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_96d5268ed10cd6e3)]
    #[bench::space_run(args = (8usize), setup = setup_native_96d5268ed10cd6e3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_96d5268ed10cd6e3)]
    #[bench::alternating(args = (10usize), setup = setup_native_96d5268ed10cd6e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_96d5268ed10cd6e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_96d5268ed10cd6e3)]
    fn native_96d5268ed10cd6e3(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_96d5268ed10cd6e3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_96d5268ed10cd6e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_96D5268ED10CD6E3,
        GROUP_NAME,
        "count_rust_s_a_za_z_96d5268ed10cd6e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_96d5268ed10cd6e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_96d5268ed10cd6e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_96d5268ed10cd6e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_96d5268ed10cd6e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_96d5268ed10cd6e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_96d5268ed10cd6e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_96d5268ed10cd6e3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_96d5268ed10cd6e3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_96d5268ed10cd6e3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_96d5268ed10cd6e3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_96d5268ed10cd6e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_96d5268ed10cd6e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_96d5268ed10cd6e3)]
    fn rust_96d5268ed10cd6e3(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_96d5268ed10cd6e3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_96d5268ed10cd6e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_96D5268ED10CD6E3,
        GROUP_NAME,
        "count_rust_s_a_za_z_96d5268ed10cd6e3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_96d5268ed10cd6e3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_96d5268ed10cd6e3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_96d5268ed10cd6e3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_96d5268ed10cd6e3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_96d5268ed10cd6e3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_96d5268ed10cd6e3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_96d5268ed10cd6e3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_96d5268ed10cd6e3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_96d5268ed10cd6e3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_96d5268ed10cd6e3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_96d5268ed10cd6e3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_96d5268ed10cd6e3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_96d5268ed10cd6e3)]
    fn reference_96d5268ed10cd6e3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_96d5268ed10cd6e3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1132ea83ec613c03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_1132EA83EC613C03, GROUP_NAME, "count_python_w_1132ea83ec613c03")]
    #[bench::empty(args = (0usize), setup = setup_native_1132ea83ec613c03)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1132ea83ec613c03)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1132ea83ec613c03)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1132ea83ec613c03)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1132ea83ec613c03)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1132ea83ec613c03)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1132ea83ec613c03)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1132ea83ec613c03)]
    #[bench::space_run(args = (8usize), setup = setup_native_1132ea83ec613c03)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1132ea83ec613c03)]
    #[bench::alternating(args = (10usize), setup = setup_native_1132ea83ec613c03)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1132ea83ec613c03)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1132ea83ec613c03)]
    fn native_1132ea83ec613c03(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1132ea83ec613c03"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1132ea83ec613c03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1132EA83EC613C03, GROUP_NAME, "count_rust_w_1132ea83ec613c03")]
    #[bench::empty(args = (0usize), setup = setup_rust_1132ea83ec613c03)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1132ea83ec613c03)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1132ea83ec613c03)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1132ea83ec613c03)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1132ea83ec613c03)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1132ea83ec613c03)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1132ea83ec613c03)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1132ea83ec613c03)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1132ea83ec613c03)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1132ea83ec613c03)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1132ea83ec613c03)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1132ea83ec613c03)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1132ea83ec613c03)]
    fn rust_1132ea83ec613c03(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1132ea83ec613c03"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1132ea83ec613c03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1132EA83EC613C03,
        GROUP_NAME,
        "count_rust_w_1132ea83ec613c03"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1132ea83ec613c03)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1132ea83ec613c03)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1132ea83ec613c03)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1132ea83ec613c03)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1132ea83ec613c03)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1132ea83ec613c03)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1132ea83ec613c03)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1132ea83ec613c03)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1132ea83ec613c03)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1132ea83ec613c03)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1132ea83ec613c03)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1132ea83ec613c03)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1132ea83ec613c03)]
    fn reference_1132ea83ec613c03(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1132ea83ec613c03"
        );
        std::hint::black_box(result)
    }
    fn setup_native_29ed3a9aaafffa16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_29ED3A9AAAFFFA16, GROUP_NAME, "count_python_w_29ed3a9aaafffa16")]
    #[bench::empty(args = (0usize), setup = setup_native_29ed3a9aaafffa16)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_29ed3a9aaafffa16)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_29ed3a9aaafffa16)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_29ed3a9aaafffa16)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_29ed3a9aaafffa16)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_29ed3a9aaafffa16)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_29ed3a9aaafffa16)]
    #[bench::zero_run(args = (7usize), setup = setup_native_29ed3a9aaafffa16)]
    #[bench::space_run(args = (8usize), setup = setup_native_29ed3a9aaafffa16)]
    #[bench::newline_run(args = (9usize), setup = setup_native_29ed3a9aaafffa16)]
    #[bench::alternating(args = (10usize), setup = setup_native_29ed3a9aaafffa16)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_29ed3a9aaafffa16)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_29ed3a9aaafffa16)]
    fn native_29ed3a9aaafffa16(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_29ed3a9aaafffa16"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_29ed3a9aaafffa16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_29ED3A9AAAFFFA16, GROUP_NAME, "count_rust_w_29ed3a9aaafffa16")]
    #[bench::empty(args = (0usize), setup = setup_rust_29ed3a9aaafffa16)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_29ed3a9aaafffa16)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_29ed3a9aaafffa16)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_29ed3a9aaafffa16)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_29ed3a9aaafffa16)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_29ed3a9aaafffa16)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_29ed3a9aaafffa16)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_29ed3a9aaafffa16)]
    #[bench::space_run(args = (8usize), setup = setup_rust_29ed3a9aaafffa16)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_29ed3a9aaafffa16)]
    #[bench::alternating(args = (10usize), setup = setup_rust_29ed3a9aaafffa16)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_29ed3a9aaafffa16)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_29ed3a9aaafffa16)]
    fn rust_29ed3a9aaafffa16(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_29ed3a9aaafffa16"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_29ed3a9aaafffa16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_29ED3A9AAAFFFA16,
        GROUP_NAME,
        "count_rust_w_29ed3a9aaafffa16"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_29ed3a9aaafffa16)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_29ed3a9aaafffa16)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_29ed3a9aaafffa16)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_29ed3a9aaafffa16)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_29ed3a9aaafffa16)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_29ed3a9aaafffa16)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_29ed3a9aaafffa16)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_29ed3a9aaafffa16)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_29ed3a9aaafffa16)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_29ed3a9aaafffa16)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_29ed3a9aaafffa16)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_29ed3a9aaafffa16)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_29ed3a9aaafffa16)]
    fn reference_29ed3a9aaafffa16(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_29ed3a9aaafffa16"
        );
        std::hint::black_box(result)
    }
    fn setup_native_45ef39acafcf91b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_45EF39ACAFCF91B6, GROUP_NAME, "count_python_w_45ef39acafcf91b6")]
    #[bench::empty(args = (0usize), setup = setup_native_45ef39acafcf91b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_45ef39acafcf91b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_45ef39acafcf91b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_45ef39acafcf91b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_45ef39acafcf91b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_45ef39acafcf91b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_45ef39acafcf91b6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_45ef39acafcf91b6)]
    #[bench::space_run(args = (8usize), setup = setup_native_45ef39acafcf91b6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_45ef39acafcf91b6)]
    #[bench::alternating(args = (10usize), setup = setup_native_45ef39acafcf91b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_45ef39acafcf91b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_45ef39acafcf91b6)]
    fn native_45ef39acafcf91b6(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_45ef39acafcf91b6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_45ef39acafcf91b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_45EF39ACAFCF91B6, GROUP_NAME, "count_rust_w_45ef39acafcf91b6")]
    #[bench::empty(args = (0usize), setup = setup_rust_45ef39acafcf91b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_45ef39acafcf91b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_45ef39acafcf91b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_45ef39acafcf91b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_45ef39acafcf91b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_45ef39acafcf91b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_45ef39acafcf91b6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_45ef39acafcf91b6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_45ef39acafcf91b6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_45ef39acafcf91b6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_45ef39acafcf91b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_45ef39acafcf91b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_45ef39acafcf91b6)]
    fn rust_45ef39acafcf91b6(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_45ef39acafcf91b6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_45ef39acafcf91b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_45EF39ACAFCF91B6,
        GROUP_NAME,
        "count_rust_w_45ef39acafcf91b6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_45ef39acafcf91b6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_45ef39acafcf91b6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_45ef39acafcf91b6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_45ef39acafcf91b6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_45ef39acafcf91b6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_45ef39acafcf91b6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_45ef39acafcf91b6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_45ef39acafcf91b6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_45ef39acafcf91b6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_45ef39acafcf91b6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_45ef39acafcf91b6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_45ef39acafcf91b6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_45ef39acafcf91b6)]
    fn reference_45ef39acafcf91b6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_45ef39acafcf91b6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a27e8864c7bfc63c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_A27E8864C7BFC63C, GROUP_NAME, "count_python_w_a27e8864c7bfc63c")]
    #[bench::empty(args = (0usize), setup = setup_native_a27e8864c7bfc63c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a27e8864c7bfc63c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a27e8864c7bfc63c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a27e8864c7bfc63c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a27e8864c7bfc63c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a27e8864c7bfc63c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a27e8864c7bfc63c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a27e8864c7bfc63c)]
    #[bench::space_run(args = (8usize), setup = setup_native_a27e8864c7bfc63c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a27e8864c7bfc63c)]
    #[bench::alternating(args = (10usize), setup = setup_native_a27e8864c7bfc63c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a27e8864c7bfc63c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a27e8864c7bfc63c)]
    fn native_a27e8864c7bfc63c(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a27e8864c7bfc63c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a27e8864c7bfc63c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A27E8864C7BFC63C, GROUP_NAME, "count_rust_w_a27e8864c7bfc63c")]
    #[bench::empty(args = (0usize), setup = setup_rust_a27e8864c7bfc63c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a27e8864c7bfc63c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a27e8864c7bfc63c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a27e8864c7bfc63c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a27e8864c7bfc63c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a27e8864c7bfc63c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a27e8864c7bfc63c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a27e8864c7bfc63c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a27e8864c7bfc63c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a27e8864c7bfc63c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a27e8864c7bfc63c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a27e8864c7bfc63c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a27e8864c7bfc63c)]
    fn rust_a27e8864c7bfc63c(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a27e8864c7bfc63c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a27e8864c7bfc63c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A27E8864C7BFC63C,
        GROUP_NAME,
        "count_rust_w_a27e8864c7bfc63c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a27e8864c7bfc63c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a27e8864c7bfc63c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a27e8864c7bfc63c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a27e8864c7bfc63c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a27e8864c7bfc63c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a27e8864c7bfc63c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a27e8864c7bfc63c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a27e8864c7bfc63c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a27e8864c7bfc63c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a27e8864c7bfc63c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a27e8864c7bfc63c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a27e8864c7bfc63c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a27e8864c7bfc63c)]
    fn reference_a27e8864c7bfc63c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a27e8864c7bfc63c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ed88cd3bf9e46252(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ED88CD3BF9E46252,
        GROUP_NAME,
        "count_python_a_za_z_d_ed88cd3bf9e46252"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ed88cd3bf9e46252)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ed88cd3bf9e46252)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ed88cd3bf9e46252)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ed88cd3bf9e46252)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ed88cd3bf9e46252)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ed88cd3bf9e46252)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ed88cd3bf9e46252)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ed88cd3bf9e46252)]
    #[bench::space_run(args = (8usize), setup = setup_native_ed88cd3bf9e46252)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ed88cd3bf9e46252)]
    #[bench::alternating(args = (10usize), setup = setup_native_ed88cd3bf9e46252)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ed88cd3bf9e46252)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ed88cd3bf9e46252)]
    fn native_ed88cd3bf9e46252(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ed88cd3bf9e46252"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ed88cd3bf9e46252(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ED88CD3BF9E46252,
        GROUP_NAME,
        "count_rust_a_za_z_d_ed88cd3bf9e46252"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ed88cd3bf9e46252)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ed88cd3bf9e46252)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ed88cd3bf9e46252)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ed88cd3bf9e46252)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ed88cd3bf9e46252)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ed88cd3bf9e46252)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ed88cd3bf9e46252)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ed88cd3bf9e46252)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ed88cd3bf9e46252)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ed88cd3bf9e46252)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ed88cd3bf9e46252)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ed88cd3bf9e46252)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ed88cd3bf9e46252)]
    fn rust_ed88cd3bf9e46252(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ed88cd3bf9e46252"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ed88cd3bf9e46252(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ED88CD3BF9E46252,
        GROUP_NAME,
        "count_rust_a_za_z_d_ed88cd3bf9e46252"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ed88cd3bf9e46252)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ed88cd3bf9e46252)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ed88cd3bf9e46252)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ed88cd3bf9e46252)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ed88cd3bf9e46252)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ed88cd3bf9e46252)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ed88cd3bf9e46252)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ed88cd3bf9e46252)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ed88cd3bf9e46252)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ed88cd3bf9e46252)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ed88cd3bf9e46252)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ed88cd3bf9e46252)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ed88cd3bf9e46252)]
    fn reference_ed88cd3bf9e46252(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ed88cd3bf9e46252"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f63502f4ff29f256(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_F63502F4FF29F256, GROUP_NAME, "count_python_w_f63502f4ff29f256")]
    #[bench::empty(args = (0usize), setup = setup_native_f63502f4ff29f256)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f63502f4ff29f256)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f63502f4ff29f256)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f63502f4ff29f256)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f63502f4ff29f256)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f63502f4ff29f256)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f63502f4ff29f256)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f63502f4ff29f256)]
    #[bench::space_run(args = (8usize), setup = setup_native_f63502f4ff29f256)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f63502f4ff29f256)]
    #[bench::alternating(args = (10usize), setup = setup_native_f63502f4ff29f256)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f63502f4ff29f256)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f63502f4ff29f256)]
    fn native_f63502f4ff29f256(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f63502f4ff29f256"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f63502f4ff29f256(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F63502F4FF29F256, GROUP_NAME, "count_rust_w_f63502f4ff29f256")]
    #[bench::empty(args = (0usize), setup = setup_rust_f63502f4ff29f256)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f63502f4ff29f256)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f63502f4ff29f256)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f63502f4ff29f256)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f63502f4ff29f256)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f63502f4ff29f256)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f63502f4ff29f256)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f63502f4ff29f256)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f63502f4ff29f256)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f63502f4ff29f256)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f63502f4ff29f256)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f63502f4ff29f256)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f63502f4ff29f256)]
    fn rust_f63502f4ff29f256(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f63502f4ff29f256"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f63502f4ff29f256(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F63502F4FF29F256,
        GROUP_NAME,
        "count_rust_w_f63502f4ff29f256"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f63502f4ff29f256)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f63502f4ff29f256)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f63502f4ff29f256)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f63502f4ff29f256)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f63502f4ff29f256)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f63502f4ff29f256)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f63502f4ff29f256)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f63502f4ff29f256)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f63502f4ff29f256)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f63502f4ff29f256)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f63502f4ff29f256)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f63502f4ff29f256)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f63502f4ff29f256)]
    fn reference_f63502f4ff29f256(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f63502f4ff29f256"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ec9790cb5214a597(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_EC9790CB5214A597, GROUP_NAME, "count_python_s_ec9790cb5214a597")]
    #[bench::empty(args = (0usize), setup = setup_native_ec9790cb5214a597)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ec9790cb5214a597)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ec9790cb5214a597)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ec9790cb5214a597)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ec9790cb5214a597)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ec9790cb5214a597)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ec9790cb5214a597)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ec9790cb5214a597)]
    #[bench::space_run(args = (8usize), setup = setup_native_ec9790cb5214a597)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ec9790cb5214a597)]
    #[bench::alternating(args = (10usize), setup = setup_native_ec9790cb5214a597)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ec9790cb5214a597)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ec9790cb5214a597)]
    fn native_ec9790cb5214a597(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ec9790cb5214a597"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec9790cb5214a597(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EC9790CB5214A597, GROUP_NAME, "count_rust_s_ec9790cb5214a597")]
    #[bench::empty(args = (0usize), setup = setup_rust_ec9790cb5214a597)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec9790cb5214a597)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec9790cb5214a597)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec9790cb5214a597)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec9790cb5214a597)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec9790cb5214a597)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec9790cb5214a597)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec9790cb5214a597)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec9790cb5214a597)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec9790cb5214a597)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec9790cb5214a597)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec9790cb5214a597)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec9790cb5214a597)]
    fn rust_ec9790cb5214a597(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec9790cb5214a597"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec9790cb5214a597(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC9790CB5214A597,
        GROUP_NAME,
        "count_rust_s_ec9790cb5214a597"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec9790cb5214a597)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec9790cb5214a597)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec9790cb5214a597)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec9790cb5214a597)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec9790cb5214a597)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec9790cb5214a597)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec9790cb5214a597)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec9790cb5214a597)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec9790cb5214a597)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec9790cb5214a597)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec9790cb5214a597)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec9790cb5214a597)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec9790cb5214a597)]
    fn reference_ec9790cb5214a597(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec9790cb5214a597"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ac57c26d63d2331d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AC57C26D63D2331D,
        GROUP_NAME,
        "count_python_w_s_w_s_ac57c26d63d2331d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ac57c26d63d2331d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ac57c26d63d2331d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ac57c26d63d2331d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ac57c26d63d2331d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ac57c26d63d2331d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ac57c26d63d2331d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ac57c26d63d2331d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ac57c26d63d2331d)]
    #[bench::space_run(args = (8usize), setup = setup_native_ac57c26d63d2331d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ac57c26d63d2331d)]
    #[bench::alternating(args = (10usize), setup = setup_native_ac57c26d63d2331d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ac57c26d63d2331d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ac57c26d63d2331d)]
    fn native_ac57c26d63d2331d(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ac57c26d63d2331d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ac57c26d63d2331d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AC57C26D63D2331D,
        GROUP_NAME,
        "count_rust_w_s_w_s_ac57c26d63d2331d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ac57c26d63d2331d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ac57c26d63d2331d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ac57c26d63d2331d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ac57c26d63d2331d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ac57c26d63d2331d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ac57c26d63d2331d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ac57c26d63d2331d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ac57c26d63d2331d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ac57c26d63d2331d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ac57c26d63d2331d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ac57c26d63d2331d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ac57c26d63d2331d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ac57c26d63d2331d)]
    fn rust_ac57c26d63d2331d(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ac57c26d63d2331d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ac57c26d63d2331d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AC57C26D63D2331D,
        GROUP_NAME,
        "count_rust_w_s_w_s_ac57c26d63d2331d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ac57c26d63d2331d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ac57c26d63d2331d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ac57c26d63d2331d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ac57c26d63d2331d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ac57c26d63d2331d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ac57c26d63d2331d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ac57c26d63d2331d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ac57c26d63d2331d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ac57c26d63d2331d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ac57c26d63d2331d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ac57c26d63d2331d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ac57c26d63d2331d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ac57c26d63d2331d)]
    fn reference_ac57c26d63d2331d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ac57c26d63d2331d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_254c499900fab967(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_254C499900FAB967,
        GROUP_NAME,
        "count_python_w_s_254c499900fab967"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_254c499900fab967)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_254c499900fab967)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_254c499900fab967)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_254c499900fab967)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_254c499900fab967)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_254c499900fab967)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_254c499900fab967)]
    #[bench::zero_run(args = (7usize), setup = setup_native_254c499900fab967)]
    #[bench::space_run(args = (8usize), setup = setup_native_254c499900fab967)]
    #[bench::newline_run(args = (9usize), setup = setup_native_254c499900fab967)]
    #[bench::alternating(args = (10usize), setup = setup_native_254c499900fab967)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_254c499900fab967)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_254c499900fab967)]
    fn native_254c499900fab967(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_254c499900fab967"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_254c499900fab967(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_254C499900FAB967, GROUP_NAME, "count_rust_w_s_254c499900fab967")]
    #[bench::empty(args = (0usize), setup = setup_rust_254c499900fab967)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_254c499900fab967)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_254c499900fab967)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_254c499900fab967)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_254c499900fab967)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_254c499900fab967)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_254c499900fab967)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_254c499900fab967)]
    #[bench::space_run(args = (8usize), setup = setup_rust_254c499900fab967)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_254c499900fab967)]
    #[bench::alternating(args = (10usize), setup = setup_rust_254c499900fab967)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_254c499900fab967)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_254c499900fab967)]
    fn rust_254c499900fab967(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_254c499900fab967"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_254c499900fab967(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_254C499900FAB967,
        GROUP_NAME,
        "count_rust_w_s_254c499900fab967"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_254c499900fab967)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_254c499900fab967)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_254c499900fab967)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_254c499900fab967)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_254c499900fab967)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_254c499900fab967)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_254c499900fab967)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_254c499900fab967)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_254c499900fab967)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_254c499900fab967)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_254c499900fab967)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_254c499900fab967)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_254c499900fab967)]
    fn reference_254c499900fab967(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_254c499900fab967"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6930d4f8df2ffd29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6930D4F8DF2FFD29,
        GROUP_NAME,
        "count_python_w_w_6930d4f8df2ffd29"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6930d4f8df2ffd29)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6930d4f8df2ffd29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6930d4f8df2ffd29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6930d4f8df2ffd29)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6930d4f8df2ffd29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6930d4f8df2ffd29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6930d4f8df2ffd29)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6930d4f8df2ffd29)]
    #[bench::space_run(args = (8usize), setup = setup_native_6930d4f8df2ffd29)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6930d4f8df2ffd29)]
    #[bench::alternating(args = (10usize), setup = setup_native_6930d4f8df2ffd29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6930d4f8df2ffd29)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6930d4f8df2ffd29)]
    fn native_6930d4f8df2ffd29(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6930d4f8df2ffd29"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6930d4f8df2ffd29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6930D4F8DF2FFD29, GROUP_NAME, "count_rust_w_w_6930d4f8df2ffd29")]
    #[bench::empty(args = (0usize), setup = setup_rust_6930d4f8df2ffd29)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6930d4f8df2ffd29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6930d4f8df2ffd29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6930d4f8df2ffd29)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6930d4f8df2ffd29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6930d4f8df2ffd29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6930d4f8df2ffd29)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6930d4f8df2ffd29)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6930d4f8df2ffd29)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6930d4f8df2ffd29)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6930d4f8df2ffd29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6930d4f8df2ffd29)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6930d4f8df2ffd29)]
    fn rust_6930d4f8df2ffd29(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6930d4f8df2ffd29"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6930d4f8df2ffd29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6930D4F8DF2FFD29,
        GROUP_NAME,
        "count_rust_w_w_6930d4f8df2ffd29"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6930d4f8df2ffd29)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6930d4f8df2ffd29)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6930d4f8df2ffd29)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6930d4f8df2ffd29)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6930d4f8df2ffd29)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6930d4f8df2ffd29)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6930d4f8df2ffd29)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6930d4f8df2ffd29)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6930d4f8df2ffd29)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6930d4f8df2ffd29)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6930d4f8df2ffd29)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6930d4f8df2ffd29)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6930d4f8df2ffd29)]
    fn reference_6930d4f8df2ffd29(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6930d4f8df2ffd29"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cefd4d990512acc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CEFD4D990512ACC0,
        GROUP_NAME,
        "count_python_s_2_s_s_cefd4d990512acc0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cefd4d990512acc0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cefd4d990512acc0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cefd4d990512acc0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cefd4d990512acc0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cefd4d990512acc0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cefd4d990512acc0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cefd4d990512acc0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cefd4d990512acc0)]
    #[bench::space_run(args = (8usize), setup = setup_native_cefd4d990512acc0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cefd4d990512acc0)]
    #[bench::alternating(args = (10usize), setup = setup_native_cefd4d990512acc0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cefd4d990512acc0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cefd4d990512acc0)]
    fn native_cefd4d990512acc0(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cefd4d990512acc0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cefd4d990512acc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CEFD4D990512ACC0,
        GROUP_NAME,
        "count_rust_s_2_s_s_cefd4d990512acc0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cefd4d990512acc0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cefd4d990512acc0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cefd4d990512acc0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cefd4d990512acc0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cefd4d990512acc0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cefd4d990512acc0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cefd4d990512acc0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cefd4d990512acc0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cefd4d990512acc0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cefd4d990512acc0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cefd4d990512acc0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cefd4d990512acc0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cefd4d990512acc0)]
    fn rust_cefd4d990512acc0(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cefd4d990512acc0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cefd4d990512acc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CEFD4D990512ACC0,
        GROUP_NAME,
        "count_rust_s_2_s_s_cefd4d990512acc0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cefd4d990512acc0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cefd4d990512acc0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cefd4d990512acc0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cefd4d990512acc0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cefd4d990512acc0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cefd4d990512acc0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cefd4d990512acc0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cefd4d990512acc0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cefd4d990512acc0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cefd4d990512acc0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cefd4d990512acc0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cefd4d990512acc0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cefd4d990512acc0)]
    fn reference_cefd4d990512acc0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cefd4d990512acc0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d8fa10506237f933(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D8FA10506237F933,
        GROUP_NAME,
        "count_python_s_s_s_d8fa10506237f933"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d8fa10506237f933)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d8fa10506237f933)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d8fa10506237f933)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d8fa10506237f933)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d8fa10506237f933)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d8fa10506237f933)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d8fa10506237f933)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d8fa10506237f933)]
    #[bench::space_run(args = (8usize), setup = setup_native_d8fa10506237f933)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d8fa10506237f933)]
    #[bench::alternating(args = (10usize), setup = setup_native_d8fa10506237f933)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d8fa10506237f933)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d8fa10506237f933)]
    fn native_d8fa10506237f933(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d8fa10506237f933"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d8fa10506237f933(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D8FA10506237F933, GROUP_NAME, "count_rust_s_s_s_d8fa10506237f933")]
    #[bench::empty(args = (0usize), setup = setup_rust_d8fa10506237f933)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d8fa10506237f933)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d8fa10506237f933)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d8fa10506237f933)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d8fa10506237f933)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d8fa10506237f933)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d8fa10506237f933)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d8fa10506237f933)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d8fa10506237f933)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d8fa10506237f933)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d8fa10506237f933)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d8fa10506237f933)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d8fa10506237f933)]
    fn rust_d8fa10506237f933(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d8fa10506237f933"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d8fa10506237f933(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D8FA10506237F933,
        GROUP_NAME,
        "count_rust_s_s_s_d8fa10506237f933"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d8fa10506237f933)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d8fa10506237f933)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d8fa10506237f933)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d8fa10506237f933)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d8fa10506237f933)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d8fa10506237f933)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d8fa10506237f933)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d8fa10506237f933)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d8fa10506237f933)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d8fa10506237f933)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d8fa10506237f933)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d8fa10506237f933)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d8fa10506237f933)]
    fn reference_d8fa10506237f933(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d8fa10506237f933"
        );
        std::hint::black_box(result)
    }
    fn setup_native_087f8335e80da067(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_087F8335E80DA067,
        GROUP_NAME,
        "count_python_s_template_s_s_087f8335e80da067"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_087f8335e80da067)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_087f8335e80da067)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_087f8335e80da067)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_087f8335e80da067)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_087f8335e80da067)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_087f8335e80da067)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_087f8335e80da067)]
    #[bench::zero_run(args = (7usize), setup = setup_native_087f8335e80da067)]
    #[bench::space_run(args = (8usize), setup = setup_native_087f8335e80da067)]
    #[bench::newline_run(args = (9usize), setup = setup_native_087f8335e80da067)]
    #[bench::alternating(args = (10usize), setup = setup_native_087f8335e80da067)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_087f8335e80da067)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_087f8335e80da067)]
    fn native_087f8335e80da067(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_087f8335e80da067"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_087f8335e80da067(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_087F8335E80DA067,
        GROUP_NAME,
        "count_rust_s_template_s_s_087f8335e80da067"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_087f8335e80da067)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_087f8335e80da067)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_087f8335e80da067)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_087f8335e80da067)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_087f8335e80da067)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_087f8335e80da067)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_087f8335e80da067)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_087f8335e80da067)]
    #[bench::space_run(args = (8usize), setup = setup_rust_087f8335e80da067)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_087f8335e80da067)]
    #[bench::alternating(args = (10usize), setup = setup_rust_087f8335e80da067)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_087f8335e80da067)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_087f8335e80da067)]
    fn rust_087f8335e80da067(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_087f8335e80da067"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_087f8335e80da067(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_087F8335E80DA067,
        GROUP_NAME,
        "count_rust_s_template_s_s_087f8335e80da067"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_087f8335e80da067)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_087f8335e80da067)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_087f8335e80da067)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_087f8335e80da067)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_087f8335e80da067)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_087f8335e80da067)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_087f8335e80da067)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_087f8335e80da067)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_087f8335e80da067)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_087f8335e80da067)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_087f8335e80da067)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_087f8335e80da067)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_087f8335e80da067)]
    fn reference_087f8335e80da067(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_087f8335e80da067"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0e8aa7093f4f89cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0E8AA7093F4F89CD,
        GROUP_NAME,
        "count_python_s_toctree_s_s_0e8aa7093f4f89cd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0e8aa7093f4f89cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0e8aa7093f4f89cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0e8aa7093f4f89cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0e8aa7093f4f89cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0e8aa7093f4f89cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0e8aa7093f4f89cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0e8aa7093f4f89cd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0e8aa7093f4f89cd)]
    #[bench::space_run(args = (8usize), setup = setup_native_0e8aa7093f4f89cd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0e8aa7093f4f89cd)]
    #[bench::alternating(args = (10usize), setup = setup_native_0e8aa7093f4f89cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0e8aa7093f4f89cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0e8aa7093f4f89cd)]
    fn native_0e8aa7093f4f89cd(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0e8aa7093f4f89cd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0e8aa7093f4f89cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0E8AA7093F4F89CD,
        GROUP_NAME,
        "count_rust_s_toctree_s_s_0e8aa7093f4f89cd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0e8aa7093f4f89cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0e8aa7093f4f89cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0e8aa7093f4f89cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0e8aa7093f4f89cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0e8aa7093f4f89cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0e8aa7093f4f89cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0e8aa7093f4f89cd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0e8aa7093f4f89cd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0e8aa7093f4f89cd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0e8aa7093f4f89cd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0e8aa7093f4f89cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0e8aa7093f4f89cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0e8aa7093f4f89cd)]
    fn rust_0e8aa7093f4f89cd(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0e8aa7093f4f89cd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0e8aa7093f4f89cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0E8AA7093F4F89CD,
        GROUP_NAME,
        "count_rust_s_toctree_s_s_0e8aa7093f4f89cd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0e8aa7093f4f89cd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0e8aa7093f4f89cd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0e8aa7093f4f89cd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0e8aa7093f4f89cd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0e8aa7093f4f89cd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0e8aa7093f4f89cd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0e8aa7093f4f89cd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0e8aa7093f4f89cd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0e8aa7093f4f89cd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0e8aa7093f4f89cd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0e8aa7093f4f89cd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0e8aa7093f4f89cd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0e8aa7093f4f89cd)]
    fn reference_0e8aa7093f4f89cd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0e8aa7093f4f89cd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0f0e4bdddbd82bd8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0F0E4BDDDBD82BD8,
        GROUP_NAME,
        "count_python_s_recursive_s_0f0e4bdddbd82bd8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0f0e4bdddbd82bd8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0f0e4bdddbd82bd8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0f0e4bdddbd82bd8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0f0e4bdddbd82bd8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0f0e4bdddbd82bd8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0f0e4bdddbd82bd8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0f0e4bdddbd82bd8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0f0e4bdddbd82bd8)]
    #[bench::space_run(args = (8usize), setup = setup_native_0f0e4bdddbd82bd8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0f0e4bdddbd82bd8)]
    #[bench::alternating(args = (10usize), setup = setup_native_0f0e4bdddbd82bd8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0f0e4bdddbd82bd8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0f0e4bdddbd82bd8)]
    fn native_0f0e4bdddbd82bd8(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0f0e4bdddbd82bd8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0f0e4bdddbd82bd8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0F0E4BDDDBD82BD8,
        GROUP_NAME,
        "count_rust_s_recursive_s_0f0e4bdddbd82bd8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0f0e4bdddbd82bd8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0f0e4bdddbd82bd8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0f0e4bdddbd82bd8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0f0e4bdddbd82bd8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0f0e4bdddbd82bd8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0f0e4bdddbd82bd8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0f0e4bdddbd82bd8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0f0e4bdddbd82bd8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0f0e4bdddbd82bd8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0f0e4bdddbd82bd8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0f0e4bdddbd82bd8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0f0e4bdddbd82bd8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0f0e4bdddbd82bd8)]
    fn rust_0f0e4bdddbd82bd8(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0f0e4bdddbd82bd8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f0e4bdddbd82bd8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F0E4BDDDBD82BD8,
        GROUP_NAME,
        "count_rust_s_recursive_s_0f0e4bdddbd82bd8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f0e4bdddbd82bd8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f0e4bdddbd82bd8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f0e4bdddbd82bd8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f0e4bdddbd82bd8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f0e4bdddbd82bd8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f0e4bdddbd82bd8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f0e4bdddbd82bd8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f0e4bdddbd82bd8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f0e4bdddbd82bd8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f0e4bdddbd82bd8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f0e4bdddbd82bd8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f0e4bdddbd82bd8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f0e4bdddbd82bd8)]
    fn reference_0f0e4bdddbd82bd8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f0e4bdddbd82bd8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7a4aa8271e483399(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7A4AA8271E483399,
        GROUP_NAME,
        "count_python_s_s_s_7a4aa8271e483399"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7a4aa8271e483399)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7a4aa8271e483399)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7a4aa8271e483399)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7a4aa8271e483399)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7a4aa8271e483399)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7a4aa8271e483399)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7a4aa8271e483399)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7a4aa8271e483399)]
    #[bench::space_run(args = (8usize), setup = setup_native_7a4aa8271e483399)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7a4aa8271e483399)]
    #[bench::alternating(args = (10usize), setup = setup_native_7a4aa8271e483399)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7a4aa8271e483399)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7a4aa8271e483399)]
    fn native_7a4aa8271e483399(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7a4aa8271e483399"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7a4aa8271e483399(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7A4AA8271E483399, GROUP_NAME, "count_rust_s_s_s_7a4aa8271e483399")]
    #[bench::empty(args = (0usize), setup = setup_rust_7a4aa8271e483399)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7a4aa8271e483399)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7a4aa8271e483399)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7a4aa8271e483399)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7a4aa8271e483399)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7a4aa8271e483399)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7a4aa8271e483399)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7a4aa8271e483399)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7a4aa8271e483399)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7a4aa8271e483399)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7a4aa8271e483399)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7a4aa8271e483399)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7a4aa8271e483399)]
    fn rust_7a4aa8271e483399(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7a4aa8271e483399"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a4aa8271e483399(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A4AA8271E483399,
        GROUP_NAME,
        "count_rust_s_s_s_7a4aa8271e483399"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a4aa8271e483399)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a4aa8271e483399)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a4aa8271e483399)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a4aa8271e483399)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a4aa8271e483399)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a4aa8271e483399)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a4aa8271e483399)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a4aa8271e483399)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a4aa8271e483399)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a4aa8271e483399)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a4aa8271e483399)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a4aa8271e483399)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a4aa8271e483399)]
    fn reference_7a4aa8271e483399(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a4aa8271e483399"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c3a15223eecef28e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C3A15223EECEF28E,
        GROUP_NAME,
        "count_python_d_s_p_source_c3a15223eecef28e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c3a15223eecef28e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c3a15223eecef28e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c3a15223eecef28e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c3a15223eecef28e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c3a15223eecef28e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c3a15223eecef28e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c3a15223eecef28e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c3a15223eecef28e)]
    #[bench::space_run(args = (8usize), setup = setup_native_c3a15223eecef28e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c3a15223eecef28e)]
    #[bench::alternating(args = (10usize), setup = setup_native_c3a15223eecef28e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c3a15223eecef28e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c3a15223eecef28e)]
    fn native_c3a15223eecef28e(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c3a15223eecef28e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c3a15223eecef28e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C3A15223EECEF28E,
        GROUP_NAME,
        "count_rust_d_s_p_source_c3a15223eecef28e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c3a15223eecef28e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c3a15223eecef28e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c3a15223eecef28e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c3a15223eecef28e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c3a15223eecef28e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c3a15223eecef28e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c3a15223eecef28e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c3a15223eecef28e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c3a15223eecef28e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c3a15223eecef28e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c3a15223eecef28e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c3a15223eecef28e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c3a15223eecef28e)]
    fn rust_c3a15223eecef28e(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c3a15223eecef28e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c3a15223eecef28e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C3A15223EECEF28E,
        GROUP_NAME,
        "count_rust_d_s_p_source_c3a15223eecef28e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c3a15223eecef28e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c3a15223eecef28e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c3a15223eecef28e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c3a15223eecef28e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c3a15223eecef28e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c3a15223eecef28e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c3a15223eecef28e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c3a15223eecef28e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c3a15223eecef28e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c3a15223eecef28e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c3a15223eecef28e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c3a15223eecef28e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c3a15223eecef28e)]
    fn reference_c3a15223eecef28e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c3a15223eecef28e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6692b023b0bf8193(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6692B023B0BF8193,
        GROUP_NAME,
        "count_python_s_a_za_z0_6692b023b0bf8193"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6692b023b0bf8193)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6692b023b0bf8193)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6692b023b0bf8193)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6692b023b0bf8193)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6692b023b0bf8193)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6692b023b0bf8193)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6692b023b0bf8193)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6692b023b0bf8193)]
    #[bench::space_run(args = (8usize), setup = setup_native_6692b023b0bf8193)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6692b023b0bf8193)]
    #[bench::alternating(args = (10usize), setup = setup_native_6692b023b0bf8193)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6692b023b0bf8193)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6692b023b0bf8193)]
    fn native_6692b023b0bf8193(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6692b023b0bf8193"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6692b023b0bf8193(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6692B023B0BF8193,
        GROUP_NAME,
        "count_rust_s_a_za_z0_6692b023b0bf8193"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6692b023b0bf8193)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6692b023b0bf8193)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6692b023b0bf8193)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6692b023b0bf8193)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6692b023b0bf8193)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6692b023b0bf8193)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6692b023b0bf8193)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6692b023b0bf8193)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6692b023b0bf8193)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6692b023b0bf8193)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6692b023b0bf8193)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6692b023b0bf8193)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6692b023b0bf8193)]
    fn rust_6692b023b0bf8193(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6692b023b0bf8193"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6692b023b0bf8193(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6692B023B0BF8193,
        GROUP_NAME,
        "count_rust_s_a_za_z0_6692b023b0bf8193"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6692b023b0bf8193)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6692b023b0bf8193)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6692b023b0bf8193)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6692b023b0bf8193)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6692b023b0bf8193)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6692b023b0bf8193)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6692b023b0bf8193)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6692b023b0bf8193)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6692b023b0bf8193)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6692b023b0bf8193)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6692b023b0bf8193)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6692b023b0bf8193)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6692b023b0bf8193)]
    fn reference_6692b023b0bf8193(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6692b023b0bf8193"
        );
        std::hint::black_box(result)
    }
    fn setup_native_77c864695b6561e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_77C864695B6561E9,
        GROUP_NAME,
        "count_python_d_6_77c864695b6561e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_77c864695b6561e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_77c864695b6561e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_77c864695b6561e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_77c864695b6561e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_77c864695b6561e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_77c864695b6561e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_77c864695b6561e9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_77c864695b6561e9)]
    #[bench::space_run(args = (8usize), setup = setup_native_77c864695b6561e9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_77c864695b6561e9)]
    #[bench::alternating(args = (10usize), setup = setup_native_77c864695b6561e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_77c864695b6561e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_77c864695b6561e9)]
    fn native_77c864695b6561e9(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_77c864695b6561e9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_77c864695b6561e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_77C864695B6561E9, GROUP_NAME, "count_rust_d_6_77c864695b6561e9")]
    #[bench::empty(args = (0usize), setup = setup_rust_77c864695b6561e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_77c864695b6561e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_77c864695b6561e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_77c864695b6561e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_77c864695b6561e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_77c864695b6561e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_77c864695b6561e9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_77c864695b6561e9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_77c864695b6561e9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_77c864695b6561e9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_77c864695b6561e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_77c864695b6561e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_77c864695b6561e9)]
    fn rust_77c864695b6561e9(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_77c864695b6561e9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_77c864695b6561e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_77C864695B6561E9,
        GROUP_NAME,
        "count_rust_d_6_77c864695b6561e9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_77c864695b6561e9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_77c864695b6561e9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_77c864695b6561e9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_77c864695b6561e9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_77c864695b6561e9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_77c864695b6561e9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_77c864695b6561e9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_77c864695b6561e9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_77c864695b6561e9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_77c864695b6561e9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_77c864695b6561e9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_77c864695b6561e9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_77c864695b6561e9)]
    fn reference_77c864695b6561e9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_77c864695b6561e9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9d45af18e86cef43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9D45AF18E86CEF43,
        GROUP_NAME,
        "count_python_d_1_5_9d45af18e86cef43"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9d45af18e86cef43)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9d45af18e86cef43)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9d45af18e86cef43)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9d45af18e86cef43)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9d45af18e86cef43)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9d45af18e86cef43)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9d45af18e86cef43)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9d45af18e86cef43)]
    #[bench::space_run(args = (8usize), setup = setup_native_9d45af18e86cef43)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9d45af18e86cef43)]
    #[bench::alternating(args = (10usize), setup = setup_native_9d45af18e86cef43)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9d45af18e86cef43)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9d45af18e86cef43)]
    fn native_9d45af18e86cef43(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9d45af18e86cef43"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9d45af18e86cef43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9D45AF18E86CEF43, GROUP_NAME, "count_rust_d_1_5_9d45af18e86cef43")]
    #[bench::empty(args = (0usize), setup = setup_rust_9d45af18e86cef43)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9d45af18e86cef43)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9d45af18e86cef43)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9d45af18e86cef43)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9d45af18e86cef43)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9d45af18e86cef43)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9d45af18e86cef43)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9d45af18e86cef43)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9d45af18e86cef43)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9d45af18e86cef43)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9d45af18e86cef43)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9d45af18e86cef43)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9d45af18e86cef43)]
    fn rust_9d45af18e86cef43(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9d45af18e86cef43"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9d45af18e86cef43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9D45AF18E86CEF43,
        GROUP_NAME,
        "count_rust_d_1_5_9d45af18e86cef43"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9d45af18e86cef43)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9d45af18e86cef43)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9d45af18e86cef43)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9d45af18e86cef43)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9d45af18e86cef43)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9d45af18e86cef43)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9d45af18e86cef43)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9d45af18e86cef43)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9d45af18e86cef43)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9d45af18e86cef43)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9d45af18e86cef43)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9d45af18e86cef43)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9d45af18e86cef43)]
    fn reference_9d45af18e86cef43(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9d45af18e86cef43"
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
                criterion::BenchmarkId::new(NATIVE_89C73240F6E77BEA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_89c73240f6e77bea(regime);
                    bencher.iter(|| native_89c73240f6e77bea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_89C73240F6E77BEA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_89c73240f6e77bea(regime);
                    bencher.iter(|| rust_89c73240f6e77bea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_89C73240F6E77BEA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_89c73240f6e77bea(regime);
                    bencher.iter(|| reference_89c73240f6e77bea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_09566F177CDF854D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_09566f177cdf854d(regime);
                    bencher.iter(|| native_09566f177cdf854d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09566F177CDF854D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09566f177cdf854d(regime);
                    bencher.iter(|| rust_09566f177cdf854d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09566F177CDF854D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09566f177cdf854d(regime);
                    bencher.iter(|| reference_09566f177cdf854d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CE29447BB79CD63C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ce29447bb79cd63c(regime);
                    bencher.iter(|| native_ce29447bb79cd63c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CE29447BB79CD63C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ce29447bb79cd63c(regime);
                    bencher.iter(|| rust_ce29447bb79cd63c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CE29447BB79CD63C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ce29447bb79cd63c(regime);
                    bencher.iter(|| reference_ce29447bb79cd63c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0F5D9B37F0A72862.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0f5d9b37f0a72862(regime);
                    bencher.iter(|| native_0f5d9b37f0a72862(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0F5D9B37F0A72862.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0f5d9b37f0a72862(regime);
                    bencher.iter(|| rust_0f5d9b37f0a72862(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F5D9B37F0A72862.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f5d9b37f0a72862(regime);
                    bencher.iter(|| reference_0f5d9b37f0a72862(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E042A28DE01772CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e042a28de01772cc(regime);
                    bencher.iter(|| native_e042a28de01772cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E042A28DE01772CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e042a28de01772cc(regime);
                    bencher.iter(|| rust_e042a28de01772cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E042A28DE01772CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e042a28de01772cc(regime);
                    bencher.iter(|| reference_e042a28de01772cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_75A58D9E2031AB71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_75a58d9e2031ab71(regime);
                    bencher.iter(|| native_75a58d9e2031ab71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_75A58D9E2031AB71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_75a58d9e2031ab71(regime);
                    bencher.iter(|| rust_75a58d9e2031ab71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_75A58D9E2031AB71.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_75a58d9e2031ab71(regime);
                    bencher.iter(|| reference_75a58d9e2031ab71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C759477A129E67ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c759477a129e67ed(regime);
                    bencher.iter(|| native_c759477a129e67ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C759477A129E67ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c759477a129e67ed(regime);
                    bencher.iter(|| rust_c759477a129e67ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C759477A129E67ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c759477a129e67ed(regime);
                    bencher.iter(|| reference_c759477a129e67ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DEF7A88B83B10FD7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_def7a88b83b10fd7(regime);
                    bencher.iter(|| native_def7a88b83b10fd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DEF7A88B83B10FD7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_def7a88b83b10fd7(regime);
                    bencher.iter(|| rust_def7a88b83b10fd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DEF7A88B83B10FD7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_def7a88b83b10fd7(regime);
                    bencher.iter(|| reference_def7a88b83b10fd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_95D64DC6907661AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_95d64dc6907661ac(regime);
                    bencher.iter(|| native_95d64dc6907661ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_95D64DC6907661AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_95d64dc6907661ac(regime);
                    bencher.iter(|| rust_95d64dc6907661ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_95D64DC6907661AC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_95d64dc6907661ac(regime);
                    bencher.iter(|| reference_95d64dc6907661ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2AA2FD1DC4DC8436.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2aa2fd1dc4dc8436(regime);
                    bencher.iter(|| native_2aa2fd1dc4dc8436(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2AA2FD1DC4DC8436.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2aa2fd1dc4dc8436(regime);
                    bencher.iter(|| rust_2aa2fd1dc4dc8436(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2AA2FD1DC4DC8436.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2aa2fd1dc4dc8436(regime);
                    bencher.iter(|| reference_2aa2fd1dc4dc8436(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4DF7CEB4AFD4F76F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4df7ceb4afd4f76f(regime);
                    bencher.iter(|| native_4df7ceb4afd4f76f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4DF7CEB4AFD4F76F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4df7ceb4afd4f76f(regime);
                    bencher.iter(|| rust_4df7ceb4afd4f76f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4DF7CEB4AFD4F76F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4df7ceb4afd4f76f(regime);
                    bencher.iter(|| reference_4df7ceb4afd4f76f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_96D5268ED10CD6E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_96d5268ed10cd6e3(regime);
                    bencher.iter(|| native_96d5268ed10cd6e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_96D5268ED10CD6E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_96d5268ed10cd6e3(regime);
                    bencher.iter(|| rust_96d5268ed10cd6e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_96D5268ED10CD6E3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_96d5268ed10cd6e3(regime);
                    bencher.iter(|| reference_96d5268ed10cd6e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1132EA83EC613C03.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1132ea83ec613c03(regime);
                    bencher.iter(|| native_1132ea83ec613c03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1132EA83EC613C03.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1132ea83ec613c03(regime);
                    bencher.iter(|| rust_1132ea83ec613c03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1132EA83EC613C03.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1132ea83ec613c03(regime);
                    bencher.iter(|| reference_1132ea83ec613c03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_29ED3A9AAAFFFA16.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_29ed3a9aaafffa16(regime);
                    bencher.iter(|| native_29ed3a9aaafffa16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_29ED3A9AAAFFFA16.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_29ed3a9aaafffa16(regime);
                    bencher.iter(|| rust_29ed3a9aaafffa16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_29ED3A9AAAFFFA16.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_29ed3a9aaafffa16(regime);
                    bencher.iter(|| reference_29ed3a9aaafffa16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_45EF39ACAFCF91B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_45ef39acafcf91b6(regime);
                    bencher.iter(|| native_45ef39acafcf91b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_45EF39ACAFCF91B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_45ef39acafcf91b6(regime);
                    bencher.iter(|| rust_45ef39acafcf91b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_45EF39ACAFCF91B6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_45ef39acafcf91b6(regime);
                    bencher.iter(|| reference_45ef39acafcf91b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A27E8864C7BFC63C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a27e8864c7bfc63c(regime);
                    bencher.iter(|| native_a27e8864c7bfc63c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A27E8864C7BFC63C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a27e8864c7bfc63c(regime);
                    bencher.iter(|| rust_a27e8864c7bfc63c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A27E8864C7BFC63C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a27e8864c7bfc63c(regime);
                    bencher.iter(|| reference_a27e8864c7bfc63c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ED88CD3BF9E46252.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ed88cd3bf9e46252(regime);
                    bencher.iter(|| native_ed88cd3bf9e46252(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ED88CD3BF9E46252.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ed88cd3bf9e46252(regime);
                    bencher.iter(|| rust_ed88cd3bf9e46252(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ED88CD3BF9E46252.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ed88cd3bf9e46252(regime);
                    bencher.iter(|| reference_ed88cd3bf9e46252(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F63502F4FF29F256.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f63502f4ff29f256(regime);
                    bencher.iter(|| native_f63502f4ff29f256(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F63502F4FF29F256.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f63502f4ff29f256(regime);
                    bencher.iter(|| rust_f63502f4ff29f256(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F63502F4FF29F256.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f63502f4ff29f256(regime);
                    bencher.iter(|| reference_f63502f4ff29f256(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EC9790CB5214A597.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ec9790cb5214a597(regime);
                    bencher.iter(|| native_ec9790cb5214a597(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC9790CB5214A597.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec9790cb5214a597(regime);
                    bencher.iter(|| rust_ec9790cb5214a597(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC9790CB5214A597.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec9790cb5214a597(regime);
                    bencher.iter(|| reference_ec9790cb5214a597(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AC57C26D63D2331D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ac57c26d63d2331d(regime);
                    bencher.iter(|| native_ac57c26d63d2331d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AC57C26D63D2331D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ac57c26d63d2331d(regime);
                    bencher.iter(|| rust_ac57c26d63d2331d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AC57C26D63D2331D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ac57c26d63d2331d(regime);
                    bencher.iter(|| reference_ac57c26d63d2331d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_254C499900FAB967.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_254c499900fab967(regime);
                    bencher.iter(|| native_254c499900fab967(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_254C499900FAB967.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_254c499900fab967(regime);
                    bencher.iter(|| rust_254c499900fab967(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_254C499900FAB967.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_254c499900fab967(regime);
                    bencher.iter(|| reference_254c499900fab967(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6930D4F8DF2FFD29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6930d4f8df2ffd29(regime);
                    bencher.iter(|| native_6930d4f8df2ffd29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6930D4F8DF2FFD29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6930d4f8df2ffd29(regime);
                    bencher.iter(|| rust_6930d4f8df2ffd29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6930D4F8DF2FFD29.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6930d4f8df2ffd29(regime);
                    bencher.iter(|| reference_6930d4f8df2ffd29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CEFD4D990512ACC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cefd4d990512acc0(regime);
                    bencher.iter(|| native_cefd4d990512acc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CEFD4D990512ACC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cefd4d990512acc0(regime);
                    bencher.iter(|| rust_cefd4d990512acc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CEFD4D990512ACC0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cefd4d990512acc0(regime);
                    bencher.iter(|| reference_cefd4d990512acc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D8FA10506237F933.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d8fa10506237f933(regime);
                    bencher.iter(|| native_d8fa10506237f933(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D8FA10506237F933.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d8fa10506237f933(regime);
                    bencher.iter(|| rust_d8fa10506237f933(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D8FA10506237F933.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d8fa10506237f933(regime);
                    bencher.iter(|| reference_d8fa10506237f933(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_087F8335E80DA067.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_087f8335e80da067(regime);
                    bencher.iter(|| native_087f8335e80da067(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_087F8335E80DA067.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_087f8335e80da067(regime);
                    bencher.iter(|| rust_087f8335e80da067(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_087F8335E80DA067.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_087f8335e80da067(regime);
                    bencher.iter(|| reference_087f8335e80da067(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0E8AA7093F4F89CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0e8aa7093f4f89cd(regime);
                    bencher.iter(|| native_0e8aa7093f4f89cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0E8AA7093F4F89CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0e8aa7093f4f89cd(regime);
                    bencher.iter(|| rust_0e8aa7093f4f89cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0E8AA7093F4F89CD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0e8aa7093f4f89cd(regime);
                    bencher.iter(|| reference_0e8aa7093f4f89cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0F0E4BDDDBD82BD8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0f0e4bdddbd82bd8(regime);
                    bencher.iter(|| native_0f0e4bdddbd82bd8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0F0E4BDDDBD82BD8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0f0e4bdddbd82bd8(regime);
                    bencher.iter(|| rust_0f0e4bdddbd82bd8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F0E4BDDDBD82BD8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f0e4bdddbd82bd8(regime);
                    bencher.iter(|| reference_0f0e4bdddbd82bd8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7A4AA8271E483399.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7a4aa8271e483399(regime);
                    bencher.iter(|| native_7a4aa8271e483399(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7A4AA8271E483399.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7a4aa8271e483399(regime);
                    bencher.iter(|| rust_7a4aa8271e483399(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A4AA8271E483399.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a4aa8271e483399(regime);
                    bencher.iter(|| reference_7a4aa8271e483399(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C3A15223EECEF28E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c3a15223eecef28e(regime);
                    bencher.iter(|| native_c3a15223eecef28e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C3A15223EECEF28E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c3a15223eecef28e(regime);
                    bencher.iter(|| rust_c3a15223eecef28e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C3A15223EECEF28E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c3a15223eecef28e(regime);
                    bencher.iter(|| reference_c3a15223eecef28e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6692B023B0BF8193.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6692b023b0bf8193(regime);
                    bencher.iter(|| native_6692b023b0bf8193(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6692B023B0BF8193.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6692b023b0bf8193(regime);
                    bencher.iter(|| rust_6692b023b0bf8193(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6692B023B0BF8193.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6692b023b0bf8193(regime);
                    bencher.iter(|| reference_6692b023b0bf8193(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_77C864695B6561E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_77c864695b6561e9(regime);
                    bencher.iter(|| native_77c864695b6561e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_77C864695B6561E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_77c864695b6561e9(regime);
                    bencher.iter(|| rust_77c864695b6561e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_77C864695B6561E9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_77c864695b6561e9(regime);
                    bencher.iter(|| reference_77c864695b6561e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9D45AF18E86CEF43.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9d45af18e86cef43(regime);
                    bencher.iter(|| native_9d45af18e86cef43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9D45AF18E86CEF43.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9d45af18e86cef43(regime);
                    bencher.iter(|| rust_9d45af18e86cef43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9D45AF18E86CEF43.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9d45af18e86cef43(regime);
                    bencher.iter(|| reference_9d45af18e86cef43(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_89C73240F6E77BEA , RUST_89C73240F6E77BEA , REFERENCE_89C73240F6E77BEA , NATIVE_09566F177CDF854D , RUST_09566F177CDF854D , REFERENCE_09566F177CDF854D , NATIVE_CE29447BB79CD63C , RUST_CE29447BB79CD63C , REFERENCE_CE29447BB79CD63C , NATIVE_0F5D9B37F0A72862 , RUST_0F5D9B37F0A72862 , REFERENCE_0F5D9B37F0A72862 , NATIVE_E042A28DE01772CC , RUST_E042A28DE01772CC , REFERENCE_E042A28DE01772CC , NATIVE_75A58D9E2031AB71 , RUST_75A58D9E2031AB71 , REFERENCE_75A58D9E2031AB71 , NATIVE_C759477A129E67ED , RUST_C759477A129E67ED , REFERENCE_C759477A129E67ED , NATIVE_DEF7A88B83B10FD7 , RUST_DEF7A88B83B10FD7 , REFERENCE_DEF7A88B83B10FD7 , NATIVE_95D64DC6907661AC , RUST_95D64DC6907661AC , REFERENCE_95D64DC6907661AC , NATIVE_2AA2FD1DC4DC8436 , RUST_2AA2FD1DC4DC8436 , REFERENCE_2AA2FD1DC4DC8436 , NATIVE_4DF7CEB4AFD4F76F , RUST_4DF7CEB4AFD4F76F , REFERENCE_4DF7CEB4AFD4F76F , NATIVE_96D5268ED10CD6E3 , RUST_96D5268ED10CD6E3 , REFERENCE_96D5268ED10CD6E3 , NATIVE_1132EA83EC613C03 , RUST_1132EA83EC613C03 , REFERENCE_1132EA83EC613C03 , NATIVE_29ED3A9AAAFFFA16 , RUST_29ED3A9AAAFFFA16 , REFERENCE_29ED3A9AAAFFFA16 , NATIVE_45EF39ACAFCF91B6 , RUST_45EF39ACAFCF91B6 , REFERENCE_45EF39ACAFCF91B6 , NATIVE_A27E8864C7BFC63C , RUST_A27E8864C7BFC63C , REFERENCE_A27E8864C7BFC63C , NATIVE_ED88CD3BF9E46252 , RUST_ED88CD3BF9E46252 , REFERENCE_ED88CD3BF9E46252 , NATIVE_F63502F4FF29F256 , RUST_F63502F4FF29F256 , REFERENCE_F63502F4FF29F256 , NATIVE_EC9790CB5214A597 , RUST_EC9790CB5214A597 , REFERENCE_EC9790CB5214A597 , NATIVE_AC57C26D63D2331D , RUST_AC57C26D63D2331D , REFERENCE_AC57C26D63D2331D , NATIVE_254C499900FAB967 , RUST_254C499900FAB967 , REFERENCE_254C499900FAB967 , NATIVE_6930D4F8DF2FFD29 , RUST_6930D4F8DF2FFD29 , REFERENCE_6930D4F8DF2FFD29 , NATIVE_CEFD4D990512ACC0 , RUST_CEFD4D990512ACC0 , REFERENCE_CEFD4D990512ACC0 , NATIVE_D8FA10506237F933 , RUST_D8FA10506237F933 , REFERENCE_D8FA10506237F933 , NATIVE_087F8335E80DA067 , RUST_087F8335E80DA067 , REFERENCE_087F8335E80DA067 , NATIVE_0E8AA7093F4F89CD , RUST_0E8AA7093F4F89CD , REFERENCE_0E8AA7093F4F89CD , NATIVE_0F0E4BDDDBD82BD8 , RUST_0F0E4BDDDBD82BD8 , REFERENCE_0F0E4BDDDBD82BD8 , NATIVE_7A4AA8271E483399 , RUST_7A4AA8271E483399 , REFERENCE_7A4AA8271E483399 , NATIVE_C3A15223EECEF28E , RUST_C3A15223EECEF28E , REFERENCE_C3A15223EECEF28E , NATIVE_6692B023B0BF8193 , RUST_6692B023B0BF8193 , REFERENCE_6692B023B0BF8193 , NATIVE_77C864695B6561E9 , RUST_77C864695B6561E9 , REFERENCE_77C864695B6561E9 , NATIVE_9D45AF18E86CEF43 , RUST_9D45AF18E86CEF43 , REFERENCE_9D45AF18E86CEF43] , } , } ,);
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
