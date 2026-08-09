//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_repeat_unicode_anchored_003";
regexity::regex!(Native0, "^[\\da-z_]{1,32}$", dialect = Python);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^[\\da-z_]{1,32}$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^\\d{3}\\.html?$", dialect = Python);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^\\d{3}\\.html?$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^`{3,4}([\\w-]*)", dialect = Python);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^`{3,4}([\\w-]*)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^[ \\t]*\\s$", dialect = Python);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^[ \\t]*\\s$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^[ \\t]*!.*$", dialect = Python);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^[ \\t]*!.*$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^\\s*([A-Z])\\.", dialect = Python);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^\\s*([A-Z])\\.", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^\\s*([^=\\s;,]+)", dialect = Python);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^\\s*([^=\\s;,]+)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^\\s*(\\w+)\\s*", dialect = Python);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^\\s*(\\w+)\\s*", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^\\s*(\\w+)\\s*:", dialect = Python);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^\\s*(\\w+)\\s*:", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^[=\\s;]*", dialect = Python);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^[=\\s;]*", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^[^#(]*[1-9]", dialect = Python);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^[^#(]*[1-9]", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^\\s*[\\'\\\"\\(]", dialect = Python);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^\\s*[\\'\\\"\\(]", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^\\w*\\d*:", dialect = Python);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^\\w*\\d*:", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^\\s*[+-]?[0-9]+\\.[0-9]*$", dialect = Python);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^\\s*[+-]?[0-9]+\\.[0-9]*$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^\\s*\\[(?P<header>[^]]+)\\]", dialect = Python);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^\\s*\\[(?P<header>[^]]+)\\]", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "^[\\w \\W]*-(?P<res>\\w*).mp4[\\W \\w]*",
    dialect = Python
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "^[\\w \\W]*-(?P<res>\\w*).mp4[\\W \\w]*",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^\\s*````", dialect = Python);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^\\s*````", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^\\s*<BLANKLINE>", dialect = Python);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^\\s*<BLANKLINE>", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^[^/]*\\.dist-info/METADATA$", dialect = Python);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^[^/]*\\.dist-info/METADATA$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^\\s*\\.\\.\\s+(current)?module::\\s*([a-zA-Z0-9_.]+)\\s*$",
    dialect = Python
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "^\\s*\\.\\.\\s+(current)?module::\\s*([a-zA-Z0-9_.]+)\\s*$",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^\\s*from\\s+\\.(\\S+)\\s+import",
    dialect = Python
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^\\s*from\\s+\\.(\\S+)\\s+import", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^\\s*import\\s+\\.(\\S+)\\s*$", dialect = Python);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^\\s*import\\s+\\.(\\S+)\\s*$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^\\s*\\.\\.\\s+automodule::\\s*([A-Za-z0-9_.]+)\\s*$",
    dialect = Python
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^\\s*\\.\\.\\s+automodule::\\s*([A-Za-z0-9_.]+)\\s*$",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^\\s*@\\[toc\\]\\([^)]+\\)\\s*$",
    dialect = Python
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^\\s*@\\[toc\\]\\([^)]+\\)\\s*$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^\\s*branch\\s*([^\\s(]+)\\s*\\(.*",
    dialect = Python
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^\\s*branch\\s*([^\\s(]+)\\s*\\(.*", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^\\s*=\\s*([^\\s;,]*)", dialect = Python);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^\\s*=\\s*([^\\s;,]*)", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^\\s*history:\\s*$", dialect = Python);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^\\s*history:\\s*$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^.*libtool: file: .* has no symbols$",
    dialect = Python
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "^.*libtool: file: .* has no symbols$",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "^\\s*#.*coding[:=]\\s*([-\\w.]+)",
    dialect = Python
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^\\s*#.*coding[:=]\\s*([-\\w.]+)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^\\s*\\{.*\\}\\s*$", dialect = Python);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^\\s*\\{.*\\}\\s*$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "^\\s*--\\s*No entries\\s*--\\s*$",
    dialect = Python
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^\\s*--\\s*No entries\\s*--\\s*$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "^\\s*include-system-site-packages\\s*=\\s*true\\s*$",
    dialect = Python
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "^\\s*include-system-site-packages\\s*=\\s*true\\s*$",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 11254usize,
        id: "a44efb02ebe5044e",
        pattern: "^[\\da-z_]{1,32}$",
        engine: "Python re",
        url: "https://github.com/python-telegram-bot/python-telegram-bot/blob/d3b69d2e9fb7af6c796f84516cfda751752c7cb7/src/telegram/ext/_handlers/commandhandler.py#L142",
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
        index: 11992usize,
        id: "d0f93c8272b182ce",
        pattern: "^\\d{3}\\.html?$",
        engine: "Python re",
        url: "https://github.com/mkdocs/mkdocs/blob/2862536793b3c67d9d83c33e0dd6d50a791928f8/mkdocs/utils/__init__.py#L161",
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
        index: 12368usize,
        id: "e73b46d56d726643",
        pattern: "^`{3,4}([\\w-]*)",
        engine: "Python re",
        url: "https://github.com/fastapi/fastapi/blob/9a8a13f50f710c2f31845182a277a0b6dba8e146/scripts/doc_parsing_utils.py#L28",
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
        index: 10924usize,
        id: "27baa0140d6bbc34",
        pattern: "^[ \\t]*\\s$",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/util/nodes.py#L301",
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
        index: 15033usize,
        id: "f1b85357e665ca80",
        pattern: "^[ \\t]*!.*$",
        engine: "Python re",
        url: "https://github.com/aradi/fypp/blob/fc255be56ee2b0ad5833ecb567a477db2cc61167/src/fypp.py#L131",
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
        index: 15316usize,
        id: "570d898154c6e861",
        pattern: "^\\s*([A-Z])\\.",
        engine: "Python re",
        url: "https://github.com/xjtupanda/Tango/blob/03b6d71a4e0d114beff6756785413dbffa5afb69/lmms-eval/lmms_eval/tasks/mirb/utils.py#L110",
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
        index: 12087usize,
        id: "3b5696f737eaa643",
        pattern: "^\\s*([^=\\s;,]+)",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/http/cookiejar.py#L345",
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
        index: 12104usize,
        id: "68b60ca43cf8dfb0",
        pattern: "^\\s*(\\w+)\\s*",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/distlib/compat.py#L985",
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
        index: 12105usize,
        id: "e63705139ae3d77e",
        pattern: "^\\s*(\\w+)\\s*:",
        engine: "Python re",
        url: "https://github.com/sympy/sympy/blob/5746517ff8774ae6a1de9c4addd23be77161c7f8/sympy/parsing/maxima.py#L49",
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
        index: 11140usize,
        id: "3520f5dcf23496de",
        pattern: "^[=\\s;]*",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/http/cookiejar.py#L426",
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
        index: 11325usize,
        id: "3275c85793edaee5",
        pattern: "^[^#(]*[1-9]",
        engine: "Python re",
        url: "https://github.com/pandas-dev/pandas/blob/6eba694f5d8555717aea3acca35869537ba4856b/pandas/io/formats/excel.py#L415",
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
        index: 12177usize,
        id: "bbcbc1ab2b89dbc7",
        pattern: "^\\s*[\\'\\\"\\(]",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/dialects/mysql/base.py#L2104",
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
        index: 12300usize,
        id: "26db38daf24b16aa",
        pattern: "^\\w*\\d*:",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/facts/network/aix.py#L75",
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
        index: 12172usize,
        id: "158018b5d5a45d9e",
        pattern: "^\\s*[+-]?[0-9]+\\.[0-9]*$",
        engine: "Python re",
        url: "https://github.com/pandas-dev/pandas/blob/6eba694f5d8555717aea3acca35869537ba4856b/pandas/io/formats/format.py#L1807",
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
        index: 12202usize,
        id: "ec30f34d19ef62bb",
        pattern: "^\\s*\\[(?P<header>[^]]+)\\]",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/customizations/configure/writer.py#L20",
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
        index: 11284usize,
        id: "9956772e4a39b5f4",
        pattern: "^[\\w \\W]*-(?P<res>\\w*).mp4[\\W \\w]*",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/alura.py#L56",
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
        index: 12213usize,
        id: "1d3875e5e3fd1a22",
        pattern: "^\\s*````",
        engine: "Python re",
        url: "https://github.com/fastapi/fastapi/blob/9a8a13f50f710c2f31845182a277a0b6dba8e146/scripts/docs.py#L63",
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
        index: 12140usize,
        id: "f8511dc290abed1c",
        pattern: "^\\s*<BLANKLINE>",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/ext/doctest.py#L41",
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
        index: 11355usize,
        id: "1942b523de8ebaf7",
        pattern: "^[^/]*\\.dist-info/METADATA$",
        engine: "Python re",
        url: "https://github.com/python-poetry/poetry/blob/5370f1397073fb885f2ad80816d03fc07c81c978/src/poetry/inspection/lazy_wheel.py#L499",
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
        index: 12195usize,
        id: "920e433272432c02",
        pattern: "^\\s*\\.\\.\\s+(current)?module::\\s*([a-zA-Z0-9_.]+)\\s*$",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/ext/autosummary/generate.py#L797",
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
        index: 12232usize,
        id: "0b5f7c45656bd48e",
        pattern: "^\\s*from\\s+\\.(\\S+)\\s+import",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/dynamic_module_utils.py#L139",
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
        index: 12239usize,
        id: "3b426fc11b4fea4d",
        pattern: "^\\s*import\\s+\\.(\\S+)\\s*$",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/dynamic_module_utils.py#L137",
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
        index: 12196usize,
        id: "90f0620d8c0da208",
        pattern: "^\\s*\\.\\.\\s+automodule::\\s*([A-Za-z0-9_.]+)\\s*$",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/ext/autosummary/generate.py#L796",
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
        index: 14949usize,
        id: "eb63fbc20f974c14",
        pattern: "^\\s*@\\[toc\\]\\([^)]+\\)\\s*$",
        engine: "Python re",
        url: "https://github.com/SigProfilerSuite/SigProfilerMatrixGenerator/blob/c790cd11f3e3b652552111048d3202008bf0afc1/mkdocs_hooks.py#L8",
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
        index: 14959usize,
        id: "5773387214738733",
        pattern: "^\\s*branch\\s*([^\\s(]+)\\s*\\(.*",
        engine: "Python re",
        url: "https://github.com/esrlabs/git-repo/blob/09f5180b06edb337b95c03af6a1f770646703a5d/subcmds/push.py#L189",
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
        index: 12144usize,
        id: "9aaa855d93df04a1",
        pattern: "^\\s*=\\s*([^\\s;,]*)",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/http/cookiejar.py#L347",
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
        index: 15509usize,
        id: "77e21a41084c0aa3",
        pattern: "^\\s*history:\\s*$",
        engine: "Python re",
        url: "https://github.com/kameas-ai/kenaz-ml/blob/ab59bba1abc12e2b5ffc1e7ec699de698212eddf/.kittify/scripts/tasks/task_helpers_shared.py#L405",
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
        index: 14942usize,
        id: "de95154f73b79876",
        pattern: "^.*libtool: file: .* has no symbols$",
        engine: "Python re",
        url: "https://github.com/charliegerard/Epoc.js/blob/e7a3d6c7d38269f8afc0f0129b4d25e05224e1b1/build/gyp-mac-tool#L232",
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
        index: 12023usize,
        id: "1b7a728079389349",
        pattern: "^\\s*#.*coding[:=]\\s*([-\\w.]+)",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/utils/openpy.py#L17",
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
        index: 12210usize,
        id: "abbdede1eb34db4f",
        pattern: "^\\s*\\{.*\\}\\s*$",
        engine: "Python re",
        url: "https://github.com/scikit-learn/scikit-learn/blob/a456b324bc68cf86ef4394f36debe83d829fb124/sklearn/externals/_arff.py#L168",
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
        index: 15496usize,
        id: "4bca243e67331c6a",
        pattern: "^\\s*--\\s*No entries\\s*--\\s*$",
        engine: "Python re",
        url: "https://github.com/ToonTamilIndia/toony/blob/3126dd122055d9c9c987df17d5ee7529d4d626b9/toony/tools/logs.py#L29",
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
        index: 12240usize,
        id: "a3d70addbf5657c8",
        pattern: "^\\s*include-system-site-packages\\s*=\\s*true\\s*$",
        engine: "Python re",
        url: "https://github.com/python-poetry/poetry/blob/5370f1397073fb885f2ad80816d03fc07c81c978/src/poetry/utils/env/virtual_env.py#L164",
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
    fn setup_native_a44efb02ebe5044e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A44EFB02EBE5044E,
        GROUP_NAME,
        "count_python_da_z_1_32_a44efb02ebe5044e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a44efb02ebe5044e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a44efb02ebe5044e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a44efb02ebe5044e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a44efb02ebe5044e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a44efb02ebe5044e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a44efb02ebe5044e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a44efb02ebe5044e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a44efb02ebe5044e)]
    #[bench::space_run(args = (8usize), setup = setup_native_a44efb02ebe5044e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a44efb02ebe5044e)]
    #[bench::alternating(args = (10usize), setup = setup_native_a44efb02ebe5044e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a44efb02ebe5044e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a44efb02ebe5044e)]
    fn native_a44efb02ebe5044e(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a44efb02ebe5044e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a44efb02ebe5044e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A44EFB02EBE5044E,
        GROUP_NAME,
        "count_rust_da_z_1_32_a44efb02ebe5044e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a44efb02ebe5044e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a44efb02ebe5044e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a44efb02ebe5044e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a44efb02ebe5044e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a44efb02ebe5044e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a44efb02ebe5044e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a44efb02ebe5044e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a44efb02ebe5044e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a44efb02ebe5044e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a44efb02ebe5044e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a44efb02ebe5044e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a44efb02ebe5044e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a44efb02ebe5044e)]
    fn rust_a44efb02ebe5044e(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a44efb02ebe5044e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a44efb02ebe5044e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A44EFB02EBE5044E,
        GROUP_NAME,
        "count_rust_da_z_1_32_a44efb02ebe5044e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a44efb02ebe5044e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a44efb02ebe5044e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a44efb02ebe5044e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a44efb02ebe5044e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a44efb02ebe5044e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a44efb02ebe5044e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a44efb02ebe5044e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a44efb02ebe5044e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a44efb02ebe5044e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a44efb02ebe5044e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a44efb02ebe5044e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a44efb02ebe5044e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a44efb02ebe5044e)]
    fn reference_a44efb02ebe5044e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a44efb02ebe5044e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d0f93c8272b182ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D0F93C8272B182CE,
        GROUP_NAME,
        "count_python_d_3_html_d0f93c8272b182ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d0f93c8272b182ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d0f93c8272b182ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d0f93c8272b182ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d0f93c8272b182ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d0f93c8272b182ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d0f93c8272b182ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d0f93c8272b182ce)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d0f93c8272b182ce)]
    #[bench::space_run(args = (8usize), setup = setup_native_d0f93c8272b182ce)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d0f93c8272b182ce)]
    #[bench::alternating(args = (10usize), setup = setup_native_d0f93c8272b182ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d0f93c8272b182ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d0f93c8272b182ce)]
    fn native_d0f93c8272b182ce(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d0f93c8272b182ce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d0f93c8272b182ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D0F93C8272B182CE,
        GROUP_NAME,
        "count_rust_d_3_html_d0f93c8272b182ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d0f93c8272b182ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d0f93c8272b182ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d0f93c8272b182ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d0f93c8272b182ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d0f93c8272b182ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d0f93c8272b182ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d0f93c8272b182ce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d0f93c8272b182ce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d0f93c8272b182ce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d0f93c8272b182ce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d0f93c8272b182ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d0f93c8272b182ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d0f93c8272b182ce)]
    fn rust_d0f93c8272b182ce(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d0f93c8272b182ce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d0f93c8272b182ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D0F93C8272B182CE,
        GROUP_NAME,
        "count_rust_d_3_html_d0f93c8272b182ce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d0f93c8272b182ce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d0f93c8272b182ce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d0f93c8272b182ce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d0f93c8272b182ce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d0f93c8272b182ce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d0f93c8272b182ce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d0f93c8272b182ce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d0f93c8272b182ce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d0f93c8272b182ce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d0f93c8272b182ce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d0f93c8272b182ce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d0f93c8272b182ce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d0f93c8272b182ce)]
    fn reference_d0f93c8272b182ce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d0f93c8272b182ce"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e73b46d56d726643(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E73B46D56D726643,
        GROUP_NAME,
        "count_python_3_4_w_e73b46d56d726643"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e73b46d56d726643)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e73b46d56d726643)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e73b46d56d726643)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e73b46d56d726643)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e73b46d56d726643)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e73b46d56d726643)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e73b46d56d726643)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e73b46d56d726643)]
    #[bench::space_run(args = (8usize), setup = setup_native_e73b46d56d726643)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e73b46d56d726643)]
    #[bench::alternating(args = (10usize), setup = setup_native_e73b46d56d726643)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e73b46d56d726643)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e73b46d56d726643)]
    fn native_e73b46d56d726643(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e73b46d56d726643"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e73b46d56d726643(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E73B46D56D726643, GROUP_NAME, "count_rust_3_4_w_e73b46d56d726643")]
    #[bench::empty(args = (0usize), setup = setup_rust_e73b46d56d726643)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e73b46d56d726643)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e73b46d56d726643)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e73b46d56d726643)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e73b46d56d726643)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e73b46d56d726643)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e73b46d56d726643)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e73b46d56d726643)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e73b46d56d726643)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e73b46d56d726643)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e73b46d56d726643)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e73b46d56d726643)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e73b46d56d726643)]
    fn rust_e73b46d56d726643(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e73b46d56d726643"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e73b46d56d726643(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E73B46D56D726643,
        GROUP_NAME,
        "count_rust_3_4_w_e73b46d56d726643"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e73b46d56d726643)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e73b46d56d726643)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e73b46d56d726643)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e73b46d56d726643)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e73b46d56d726643)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e73b46d56d726643)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e73b46d56d726643)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e73b46d56d726643)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e73b46d56d726643)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e73b46d56d726643)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e73b46d56d726643)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e73b46d56d726643)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e73b46d56d726643)]
    fn reference_e73b46d56d726643(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e73b46d56d726643"
        );
        std::hint::black_box(result)
    }
    fn setup_native_27baa0140d6bbc34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_27BAA0140D6BBC34,
        GROUP_NAME,
        "count_python_t_s_27baa0140d6bbc34"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_27baa0140d6bbc34)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_27baa0140d6bbc34)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_27baa0140d6bbc34)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_27baa0140d6bbc34)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_27baa0140d6bbc34)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_27baa0140d6bbc34)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_27baa0140d6bbc34)]
    #[bench::zero_run(args = (7usize), setup = setup_native_27baa0140d6bbc34)]
    #[bench::space_run(args = (8usize), setup = setup_native_27baa0140d6bbc34)]
    #[bench::newline_run(args = (9usize), setup = setup_native_27baa0140d6bbc34)]
    #[bench::alternating(args = (10usize), setup = setup_native_27baa0140d6bbc34)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_27baa0140d6bbc34)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_27baa0140d6bbc34)]
    fn native_27baa0140d6bbc34(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_27baa0140d6bbc34"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_27baa0140d6bbc34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_27BAA0140D6BBC34, GROUP_NAME, "count_rust_t_s_27baa0140d6bbc34")]
    #[bench::empty(args = (0usize), setup = setup_rust_27baa0140d6bbc34)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_27baa0140d6bbc34)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_27baa0140d6bbc34)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_27baa0140d6bbc34)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_27baa0140d6bbc34)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_27baa0140d6bbc34)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_27baa0140d6bbc34)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_27baa0140d6bbc34)]
    #[bench::space_run(args = (8usize), setup = setup_rust_27baa0140d6bbc34)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_27baa0140d6bbc34)]
    #[bench::alternating(args = (10usize), setup = setup_rust_27baa0140d6bbc34)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_27baa0140d6bbc34)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_27baa0140d6bbc34)]
    fn rust_27baa0140d6bbc34(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_27baa0140d6bbc34"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_27baa0140d6bbc34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_27BAA0140D6BBC34,
        GROUP_NAME,
        "count_rust_t_s_27baa0140d6bbc34"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_27baa0140d6bbc34)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_27baa0140d6bbc34)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_27baa0140d6bbc34)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_27baa0140d6bbc34)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_27baa0140d6bbc34)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_27baa0140d6bbc34)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_27baa0140d6bbc34)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_27baa0140d6bbc34)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_27baa0140d6bbc34)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_27baa0140d6bbc34)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_27baa0140d6bbc34)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_27baa0140d6bbc34)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_27baa0140d6bbc34)]
    fn reference_27baa0140d6bbc34(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_27baa0140d6bbc34"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f1b85357e665ca80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_F1B85357E665CA80, GROUP_NAME, "count_python_t_f1b85357e665ca80")]
    #[bench::empty(args = (0usize), setup = setup_native_f1b85357e665ca80)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f1b85357e665ca80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f1b85357e665ca80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f1b85357e665ca80)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f1b85357e665ca80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f1b85357e665ca80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f1b85357e665ca80)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f1b85357e665ca80)]
    #[bench::space_run(args = (8usize), setup = setup_native_f1b85357e665ca80)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f1b85357e665ca80)]
    #[bench::alternating(args = (10usize), setup = setup_native_f1b85357e665ca80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f1b85357e665ca80)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f1b85357e665ca80)]
    fn native_f1b85357e665ca80(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f1b85357e665ca80"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f1b85357e665ca80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F1B85357E665CA80, GROUP_NAME, "count_rust_t_f1b85357e665ca80")]
    #[bench::empty(args = (0usize), setup = setup_rust_f1b85357e665ca80)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f1b85357e665ca80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f1b85357e665ca80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f1b85357e665ca80)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f1b85357e665ca80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f1b85357e665ca80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f1b85357e665ca80)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f1b85357e665ca80)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f1b85357e665ca80)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f1b85357e665ca80)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f1b85357e665ca80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f1b85357e665ca80)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f1b85357e665ca80)]
    fn rust_f1b85357e665ca80(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f1b85357e665ca80"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f1b85357e665ca80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F1B85357E665CA80,
        GROUP_NAME,
        "count_rust_t_f1b85357e665ca80"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f1b85357e665ca80)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f1b85357e665ca80)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f1b85357e665ca80)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f1b85357e665ca80)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f1b85357e665ca80)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f1b85357e665ca80)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f1b85357e665ca80)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f1b85357e665ca80)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f1b85357e665ca80)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f1b85357e665ca80)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f1b85357e665ca80)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f1b85357e665ca80)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f1b85357e665ca80)]
    fn reference_f1b85357e665ca80(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f1b85357e665ca80"
        );
        std::hint::black_box(result)
    }
    fn setup_native_570d898154c6e861(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_570D898154C6E861,
        GROUP_NAME,
        "count_python_s_a_z_570d898154c6e861"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_570d898154c6e861)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_570d898154c6e861)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_570d898154c6e861)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_570d898154c6e861)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_570d898154c6e861)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_570d898154c6e861)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_570d898154c6e861)]
    #[bench::zero_run(args = (7usize), setup = setup_native_570d898154c6e861)]
    #[bench::space_run(args = (8usize), setup = setup_native_570d898154c6e861)]
    #[bench::newline_run(args = (9usize), setup = setup_native_570d898154c6e861)]
    #[bench::alternating(args = (10usize), setup = setup_native_570d898154c6e861)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_570d898154c6e861)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_570d898154c6e861)]
    fn native_570d898154c6e861(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_570d898154c6e861"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_570d898154c6e861(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_570D898154C6E861, GROUP_NAME, "count_rust_s_a_z_570d898154c6e861")]
    #[bench::empty(args = (0usize), setup = setup_rust_570d898154c6e861)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_570d898154c6e861)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_570d898154c6e861)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_570d898154c6e861)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_570d898154c6e861)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_570d898154c6e861)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_570d898154c6e861)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_570d898154c6e861)]
    #[bench::space_run(args = (8usize), setup = setup_rust_570d898154c6e861)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_570d898154c6e861)]
    #[bench::alternating(args = (10usize), setup = setup_rust_570d898154c6e861)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_570d898154c6e861)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_570d898154c6e861)]
    fn rust_570d898154c6e861(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_570d898154c6e861"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_570d898154c6e861(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_570D898154C6E861,
        GROUP_NAME,
        "count_rust_s_a_z_570d898154c6e861"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_570d898154c6e861)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_570d898154c6e861)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_570d898154c6e861)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_570d898154c6e861)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_570d898154c6e861)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_570d898154c6e861)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_570d898154c6e861)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_570d898154c6e861)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_570d898154c6e861)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_570d898154c6e861)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_570d898154c6e861)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_570d898154c6e861)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_570d898154c6e861)]
    fn reference_570d898154c6e861(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_570d898154c6e861"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3b5696f737eaa643(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3B5696F737EAA643,
        GROUP_NAME,
        "count_python_s_s_3b5696f737eaa643"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3b5696f737eaa643)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3b5696f737eaa643)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3b5696f737eaa643)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3b5696f737eaa643)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3b5696f737eaa643)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3b5696f737eaa643)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3b5696f737eaa643)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3b5696f737eaa643)]
    #[bench::space_run(args = (8usize), setup = setup_native_3b5696f737eaa643)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3b5696f737eaa643)]
    #[bench::alternating(args = (10usize), setup = setup_native_3b5696f737eaa643)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3b5696f737eaa643)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3b5696f737eaa643)]
    fn native_3b5696f737eaa643(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3b5696f737eaa643"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3b5696f737eaa643(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3B5696F737EAA643, GROUP_NAME, "count_rust_s_s_3b5696f737eaa643")]
    #[bench::empty(args = (0usize), setup = setup_rust_3b5696f737eaa643)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3b5696f737eaa643)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3b5696f737eaa643)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3b5696f737eaa643)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3b5696f737eaa643)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3b5696f737eaa643)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3b5696f737eaa643)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3b5696f737eaa643)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3b5696f737eaa643)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3b5696f737eaa643)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3b5696f737eaa643)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3b5696f737eaa643)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3b5696f737eaa643)]
    fn rust_3b5696f737eaa643(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3b5696f737eaa643"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3b5696f737eaa643(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3B5696F737EAA643,
        GROUP_NAME,
        "count_rust_s_s_3b5696f737eaa643"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3b5696f737eaa643)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3b5696f737eaa643)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3b5696f737eaa643)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3b5696f737eaa643)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3b5696f737eaa643)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3b5696f737eaa643)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3b5696f737eaa643)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3b5696f737eaa643)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3b5696f737eaa643)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3b5696f737eaa643)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3b5696f737eaa643)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3b5696f737eaa643)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3b5696f737eaa643)]
    fn reference_3b5696f737eaa643(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3b5696f737eaa643"
        );
        std::hint::black_box(result)
    }
    fn setup_native_68b60ca43cf8dfb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_68B60CA43CF8DFB0,
        GROUP_NAME,
        "count_python_s_w_s_68b60ca43cf8dfb0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_68b60ca43cf8dfb0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_68b60ca43cf8dfb0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_68b60ca43cf8dfb0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_68b60ca43cf8dfb0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_68b60ca43cf8dfb0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_68b60ca43cf8dfb0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_68b60ca43cf8dfb0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_68b60ca43cf8dfb0)]
    #[bench::space_run(args = (8usize), setup = setup_native_68b60ca43cf8dfb0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_68b60ca43cf8dfb0)]
    #[bench::alternating(args = (10usize), setup = setup_native_68b60ca43cf8dfb0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_68b60ca43cf8dfb0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_68b60ca43cf8dfb0)]
    fn native_68b60ca43cf8dfb0(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_68b60ca43cf8dfb0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_68b60ca43cf8dfb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_68B60CA43CF8DFB0, GROUP_NAME, "count_rust_s_w_s_68b60ca43cf8dfb0")]
    #[bench::empty(args = (0usize), setup = setup_rust_68b60ca43cf8dfb0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_68b60ca43cf8dfb0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_68b60ca43cf8dfb0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_68b60ca43cf8dfb0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_68b60ca43cf8dfb0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_68b60ca43cf8dfb0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_68b60ca43cf8dfb0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_68b60ca43cf8dfb0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_68b60ca43cf8dfb0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_68b60ca43cf8dfb0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_68b60ca43cf8dfb0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_68b60ca43cf8dfb0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_68b60ca43cf8dfb0)]
    fn rust_68b60ca43cf8dfb0(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_68b60ca43cf8dfb0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_68b60ca43cf8dfb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_68B60CA43CF8DFB0,
        GROUP_NAME,
        "count_rust_s_w_s_68b60ca43cf8dfb0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_68b60ca43cf8dfb0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_68b60ca43cf8dfb0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_68b60ca43cf8dfb0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_68b60ca43cf8dfb0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_68b60ca43cf8dfb0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_68b60ca43cf8dfb0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_68b60ca43cf8dfb0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_68b60ca43cf8dfb0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_68b60ca43cf8dfb0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_68b60ca43cf8dfb0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_68b60ca43cf8dfb0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_68b60ca43cf8dfb0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_68b60ca43cf8dfb0)]
    fn reference_68b60ca43cf8dfb0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_68b60ca43cf8dfb0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e63705139ae3d77e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E63705139AE3D77E,
        GROUP_NAME,
        "count_python_s_w_s_e63705139ae3d77e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e63705139ae3d77e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e63705139ae3d77e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e63705139ae3d77e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e63705139ae3d77e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e63705139ae3d77e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e63705139ae3d77e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e63705139ae3d77e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e63705139ae3d77e)]
    #[bench::space_run(args = (8usize), setup = setup_native_e63705139ae3d77e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e63705139ae3d77e)]
    #[bench::alternating(args = (10usize), setup = setup_native_e63705139ae3d77e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e63705139ae3d77e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e63705139ae3d77e)]
    fn native_e63705139ae3d77e(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e63705139ae3d77e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e63705139ae3d77e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E63705139AE3D77E, GROUP_NAME, "count_rust_s_w_s_e63705139ae3d77e")]
    #[bench::empty(args = (0usize), setup = setup_rust_e63705139ae3d77e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e63705139ae3d77e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e63705139ae3d77e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e63705139ae3d77e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e63705139ae3d77e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e63705139ae3d77e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e63705139ae3d77e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e63705139ae3d77e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e63705139ae3d77e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e63705139ae3d77e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e63705139ae3d77e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e63705139ae3d77e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e63705139ae3d77e)]
    fn rust_e63705139ae3d77e(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e63705139ae3d77e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e63705139ae3d77e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E63705139AE3D77E,
        GROUP_NAME,
        "count_rust_s_w_s_e63705139ae3d77e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e63705139ae3d77e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e63705139ae3d77e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e63705139ae3d77e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e63705139ae3d77e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e63705139ae3d77e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e63705139ae3d77e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e63705139ae3d77e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e63705139ae3d77e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e63705139ae3d77e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e63705139ae3d77e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e63705139ae3d77e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e63705139ae3d77e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e63705139ae3d77e)]
    fn reference_e63705139ae3d77e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e63705139ae3d77e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3520f5dcf23496de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_3520F5DCF23496DE, GROUP_NAME, "count_python_s_3520f5dcf23496de")]
    #[bench::empty(args = (0usize), setup = setup_native_3520f5dcf23496de)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3520f5dcf23496de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3520f5dcf23496de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3520f5dcf23496de)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3520f5dcf23496de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3520f5dcf23496de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3520f5dcf23496de)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3520f5dcf23496de)]
    #[bench::space_run(args = (8usize), setup = setup_native_3520f5dcf23496de)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3520f5dcf23496de)]
    #[bench::alternating(args = (10usize), setup = setup_native_3520f5dcf23496de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3520f5dcf23496de)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3520f5dcf23496de)]
    fn native_3520f5dcf23496de(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3520f5dcf23496de"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3520f5dcf23496de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3520F5DCF23496DE, GROUP_NAME, "count_rust_s_3520f5dcf23496de")]
    #[bench::empty(args = (0usize), setup = setup_rust_3520f5dcf23496de)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3520f5dcf23496de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3520f5dcf23496de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3520f5dcf23496de)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3520f5dcf23496de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3520f5dcf23496de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3520f5dcf23496de)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3520f5dcf23496de)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3520f5dcf23496de)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3520f5dcf23496de)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3520f5dcf23496de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3520f5dcf23496de)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3520f5dcf23496de)]
    fn rust_3520f5dcf23496de(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3520f5dcf23496de"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3520f5dcf23496de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3520F5DCF23496DE,
        GROUP_NAME,
        "count_rust_s_3520f5dcf23496de"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3520f5dcf23496de)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3520f5dcf23496de)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3520f5dcf23496de)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3520f5dcf23496de)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3520f5dcf23496de)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3520f5dcf23496de)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3520f5dcf23496de)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3520f5dcf23496de)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3520f5dcf23496de)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3520f5dcf23496de)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3520f5dcf23496de)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3520f5dcf23496de)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3520f5dcf23496de)]
    fn reference_3520f5dcf23496de(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3520f5dcf23496de"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3275c85793edaee5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3275C85793EDAEE5, GROUP_NAME, "count_rust_1_9_3275c85793edaee5")]
    #[bench::empty(args = (0usize), setup = setup_rust_3275c85793edaee5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3275c85793edaee5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3275c85793edaee5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3275c85793edaee5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3275c85793edaee5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3275c85793edaee5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3275c85793edaee5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3275c85793edaee5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3275c85793edaee5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3275c85793edaee5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3275c85793edaee5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3275c85793edaee5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3275c85793edaee5)]
    fn rust_3275c85793edaee5(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3275c85793edaee5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3275c85793edaee5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3275C85793EDAEE5,
        GROUP_NAME,
        "count_rust_1_9_3275c85793edaee5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3275c85793edaee5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3275c85793edaee5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3275c85793edaee5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3275c85793edaee5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3275c85793edaee5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3275c85793edaee5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3275c85793edaee5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3275c85793edaee5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3275c85793edaee5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3275c85793edaee5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3275c85793edaee5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3275c85793edaee5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3275c85793edaee5)]
    fn reference_3275c85793edaee5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3275c85793edaee5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bbcbc1ab2b89dbc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_BBCBC1AB2B89DBC7, GROUP_NAME, "count_python_s_bbcbc1ab2b89dbc7")]
    #[bench::empty(args = (0usize), setup = setup_native_bbcbc1ab2b89dbc7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bbcbc1ab2b89dbc7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bbcbc1ab2b89dbc7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bbcbc1ab2b89dbc7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bbcbc1ab2b89dbc7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bbcbc1ab2b89dbc7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bbcbc1ab2b89dbc7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bbcbc1ab2b89dbc7)]
    #[bench::space_run(args = (8usize), setup = setup_native_bbcbc1ab2b89dbc7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bbcbc1ab2b89dbc7)]
    #[bench::alternating(args = (10usize), setup = setup_native_bbcbc1ab2b89dbc7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bbcbc1ab2b89dbc7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bbcbc1ab2b89dbc7)]
    fn native_bbcbc1ab2b89dbc7(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bbcbc1ab2b89dbc7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bbcbc1ab2b89dbc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BBCBC1AB2B89DBC7, GROUP_NAME, "count_rust_s_bbcbc1ab2b89dbc7")]
    #[bench::empty(args = (0usize), setup = setup_rust_bbcbc1ab2b89dbc7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bbcbc1ab2b89dbc7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bbcbc1ab2b89dbc7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bbcbc1ab2b89dbc7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bbcbc1ab2b89dbc7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bbcbc1ab2b89dbc7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bbcbc1ab2b89dbc7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bbcbc1ab2b89dbc7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bbcbc1ab2b89dbc7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bbcbc1ab2b89dbc7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bbcbc1ab2b89dbc7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bbcbc1ab2b89dbc7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bbcbc1ab2b89dbc7)]
    fn rust_bbcbc1ab2b89dbc7(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bbcbc1ab2b89dbc7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bbcbc1ab2b89dbc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BBCBC1AB2B89DBC7,
        GROUP_NAME,
        "count_rust_s_bbcbc1ab2b89dbc7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bbcbc1ab2b89dbc7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bbcbc1ab2b89dbc7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bbcbc1ab2b89dbc7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bbcbc1ab2b89dbc7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bbcbc1ab2b89dbc7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bbcbc1ab2b89dbc7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bbcbc1ab2b89dbc7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bbcbc1ab2b89dbc7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bbcbc1ab2b89dbc7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bbcbc1ab2b89dbc7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bbcbc1ab2b89dbc7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bbcbc1ab2b89dbc7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bbcbc1ab2b89dbc7)]
    fn reference_bbcbc1ab2b89dbc7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bbcbc1ab2b89dbc7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_26db38daf24b16aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_26DB38DAF24B16AA,
        GROUP_NAME,
        "count_python_w_d_26db38daf24b16aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_26db38daf24b16aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_26db38daf24b16aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_26db38daf24b16aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_26db38daf24b16aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_26db38daf24b16aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_26db38daf24b16aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_26db38daf24b16aa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_26db38daf24b16aa)]
    #[bench::space_run(args = (8usize), setup = setup_native_26db38daf24b16aa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_26db38daf24b16aa)]
    #[bench::alternating(args = (10usize), setup = setup_native_26db38daf24b16aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_26db38daf24b16aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_26db38daf24b16aa)]
    fn native_26db38daf24b16aa(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_26db38daf24b16aa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_26db38daf24b16aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_26DB38DAF24B16AA, GROUP_NAME, "count_rust_w_d_26db38daf24b16aa")]
    #[bench::empty(args = (0usize), setup = setup_rust_26db38daf24b16aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_26db38daf24b16aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_26db38daf24b16aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_26db38daf24b16aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_26db38daf24b16aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_26db38daf24b16aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_26db38daf24b16aa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_26db38daf24b16aa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_26db38daf24b16aa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_26db38daf24b16aa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_26db38daf24b16aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_26db38daf24b16aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_26db38daf24b16aa)]
    fn rust_26db38daf24b16aa(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_26db38daf24b16aa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_26db38daf24b16aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_26DB38DAF24B16AA,
        GROUP_NAME,
        "count_rust_w_d_26db38daf24b16aa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_26db38daf24b16aa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_26db38daf24b16aa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_26db38daf24b16aa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_26db38daf24b16aa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_26db38daf24b16aa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_26db38daf24b16aa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_26db38daf24b16aa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_26db38daf24b16aa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_26db38daf24b16aa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_26db38daf24b16aa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_26db38daf24b16aa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_26db38daf24b16aa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_26db38daf24b16aa)]
    fn reference_26db38daf24b16aa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_26db38daf24b16aa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_158018b5d5a45d9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_158018B5D5A45D9E,
        GROUP_NAME,
        "count_python_s_0_9_0_158018b5d5a45d9e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_158018b5d5a45d9e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_158018b5d5a45d9e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_158018b5d5a45d9e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_158018b5d5a45d9e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_158018b5d5a45d9e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_158018b5d5a45d9e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_158018b5d5a45d9e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_158018b5d5a45d9e)]
    #[bench::space_run(args = (8usize), setup = setup_native_158018b5d5a45d9e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_158018b5d5a45d9e)]
    #[bench::alternating(args = (10usize), setup = setup_native_158018b5d5a45d9e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_158018b5d5a45d9e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_158018b5d5a45d9e)]
    fn native_158018b5d5a45d9e(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_158018b5d5a45d9e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_158018b5d5a45d9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_158018B5D5A45D9E,
        GROUP_NAME,
        "count_rust_s_0_9_0_158018b5d5a45d9e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_158018b5d5a45d9e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_158018b5d5a45d9e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_158018b5d5a45d9e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_158018b5d5a45d9e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_158018b5d5a45d9e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_158018b5d5a45d9e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_158018b5d5a45d9e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_158018b5d5a45d9e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_158018b5d5a45d9e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_158018b5d5a45d9e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_158018b5d5a45d9e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_158018b5d5a45d9e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_158018b5d5a45d9e)]
    fn rust_158018b5d5a45d9e(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_158018b5d5a45d9e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_158018b5d5a45d9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_158018B5D5A45D9E,
        GROUP_NAME,
        "count_rust_s_0_9_0_158018b5d5a45d9e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_158018b5d5a45d9e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_158018b5d5a45d9e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_158018b5d5a45d9e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_158018b5d5a45d9e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_158018b5d5a45d9e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_158018b5d5a45d9e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_158018b5d5a45d9e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_158018b5d5a45d9e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_158018b5d5a45d9e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_158018b5d5a45d9e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_158018b5d5a45d9e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_158018b5d5a45d9e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_158018b5d5a45d9e)]
    fn reference_158018b5d5a45d9e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_158018b5d5a45d9e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ec30f34d19ef62bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EC30F34D19EF62BB,
        GROUP_NAME,
        "count_python_s_p_header_ec30f34d19ef62bb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ec30f34d19ef62bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ec30f34d19ef62bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ec30f34d19ef62bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ec30f34d19ef62bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ec30f34d19ef62bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ec30f34d19ef62bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ec30f34d19ef62bb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ec30f34d19ef62bb)]
    #[bench::space_run(args = (8usize), setup = setup_native_ec30f34d19ef62bb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ec30f34d19ef62bb)]
    #[bench::alternating(args = (10usize), setup = setup_native_ec30f34d19ef62bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ec30f34d19ef62bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ec30f34d19ef62bb)]
    fn native_ec30f34d19ef62bb(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ec30f34d19ef62bb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec30f34d19ef62bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EC30F34D19EF62BB,
        GROUP_NAME,
        "count_rust_s_p_header_ec30f34d19ef62bb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ec30f34d19ef62bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec30f34d19ef62bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec30f34d19ef62bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec30f34d19ef62bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec30f34d19ef62bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec30f34d19ef62bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec30f34d19ef62bb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec30f34d19ef62bb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec30f34d19ef62bb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec30f34d19ef62bb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec30f34d19ef62bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec30f34d19ef62bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec30f34d19ef62bb)]
    fn rust_ec30f34d19ef62bb(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec30f34d19ef62bb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec30f34d19ef62bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC30F34D19EF62BB,
        GROUP_NAME,
        "count_rust_s_p_header_ec30f34d19ef62bb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec30f34d19ef62bb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec30f34d19ef62bb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec30f34d19ef62bb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec30f34d19ef62bb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec30f34d19ef62bb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec30f34d19ef62bb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec30f34d19ef62bb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec30f34d19ef62bb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec30f34d19ef62bb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec30f34d19ef62bb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec30f34d19ef62bb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec30f34d19ef62bb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec30f34d19ef62bb)]
    fn reference_ec30f34d19ef62bb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec30f34d19ef62bb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9956772e4a39b5f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9956772E4A39B5F4,
        GROUP_NAME,
        "count_python_w_w_p_res_9956772e4a39b5f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9956772e4a39b5f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9956772e4a39b5f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9956772e4a39b5f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9956772e4a39b5f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9956772e4a39b5f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9956772e4a39b5f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9956772e4a39b5f4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9956772e4a39b5f4)]
    #[bench::space_run(args = (8usize), setup = setup_native_9956772e4a39b5f4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9956772e4a39b5f4)]
    #[bench::alternating(args = (10usize), setup = setup_native_9956772e4a39b5f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9956772e4a39b5f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9956772e4a39b5f4)]
    fn native_9956772e4a39b5f4(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9956772e4a39b5f4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9956772e4a39b5f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9956772E4A39B5F4,
        GROUP_NAME,
        "count_rust_w_w_p_res_9956772e4a39b5f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9956772e4a39b5f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9956772e4a39b5f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9956772e4a39b5f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9956772e4a39b5f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9956772e4a39b5f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9956772e4a39b5f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9956772e4a39b5f4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9956772e4a39b5f4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9956772e4a39b5f4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9956772e4a39b5f4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9956772e4a39b5f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9956772e4a39b5f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9956772e4a39b5f4)]
    fn rust_9956772e4a39b5f4(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9956772e4a39b5f4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9956772e4a39b5f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9956772E4A39B5F4,
        GROUP_NAME,
        "count_rust_w_w_p_res_9956772e4a39b5f4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9956772e4a39b5f4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9956772e4a39b5f4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9956772e4a39b5f4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9956772e4a39b5f4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9956772e4a39b5f4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9956772e4a39b5f4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9956772e4a39b5f4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9956772e4a39b5f4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9956772e4a39b5f4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9956772e4a39b5f4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9956772e4a39b5f4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9956772e4a39b5f4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9956772e4a39b5f4)]
    fn reference_9956772e4a39b5f4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9956772e4a39b5f4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1d3875e5e3fd1a22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_1D3875E5E3FD1A22, GROUP_NAME, "count_python_s_1d3875e5e3fd1a22")]
    #[bench::empty(args = (0usize), setup = setup_native_1d3875e5e3fd1a22)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1d3875e5e3fd1a22)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1d3875e5e3fd1a22)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1d3875e5e3fd1a22)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1d3875e5e3fd1a22)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1d3875e5e3fd1a22)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1d3875e5e3fd1a22)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1d3875e5e3fd1a22)]
    #[bench::space_run(args = (8usize), setup = setup_native_1d3875e5e3fd1a22)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1d3875e5e3fd1a22)]
    #[bench::alternating(args = (10usize), setup = setup_native_1d3875e5e3fd1a22)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1d3875e5e3fd1a22)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1d3875e5e3fd1a22)]
    fn native_1d3875e5e3fd1a22(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1d3875e5e3fd1a22"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1d3875e5e3fd1a22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1D3875E5E3FD1A22, GROUP_NAME, "count_rust_s_1d3875e5e3fd1a22")]
    #[bench::empty(args = (0usize), setup = setup_rust_1d3875e5e3fd1a22)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1d3875e5e3fd1a22)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1d3875e5e3fd1a22)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1d3875e5e3fd1a22)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1d3875e5e3fd1a22)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1d3875e5e3fd1a22)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1d3875e5e3fd1a22)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1d3875e5e3fd1a22)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1d3875e5e3fd1a22)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1d3875e5e3fd1a22)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1d3875e5e3fd1a22)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1d3875e5e3fd1a22)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1d3875e5e3fd1a22)]
    fn rust_1d3875e5e3fd1a22(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1d3875e5e3fd1a22"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1d3875e5e3fd1a22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1D3875E5E3FD1A22,
        GROUP_NAME,
        "count_rust_s_1d3875e5e3fd1a22"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1d3875e5e3fd1a22)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1d3875e5e3fd1a22)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1d3875e5e3fd1a22)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1d3875e5e3fd1a22)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1d3875e5e3fd1a22)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1d3875e5e3fd1a22)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1d3875e5e3fd1a22)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1d3875e5e3fd1a22)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1d3875e5e3fd1a22)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1d3875e5e3fd1a22)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1d3875e5e3fd1a22)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1d3875e5e3fd1a22)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1d3875e5e3fd1a22)]
    fn reference_1d3875e5e3fd1a22(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1d3875e5e3fd1a22"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f8511dc290abed1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F8511DC290ABED1C,
        GROUP_NAME,
        "count_python_s_blankline_f8511dc290abed1c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f8511dc290abed1c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f8511dc290abed1c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f8511dc290abed1c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f8511dc290abed1c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f8511dc290abed1c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f8511dc290abed1c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f8511dc290abed1c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f8511dc290abed1c)]
    #[bench::space_run(args = (8usize), setup = setup_native_f8511dc290abed1c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f8511dc290abed1c)]
    #[bench::alternating(args = (10usize), setup = setup_native_f8511dc290abed1c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f8511dc290abed1c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f8511dc290abed1c)]
    fn native_f8511dc290abed1c(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f8511dc290abed1c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f8511dc290abed1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F8511DC290ABED1C,
        GROUP_NAME,
        "count_rust_s_blankline_f8511dc290abed1c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f8511dc290abed1c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f8511dc290abed1c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f8511dc290abed1c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f8511dc290abed1c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f8511dc290abed1c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f8511dc290abed1c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f8511dc290abed1c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f8511dc290abed1c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f8511dc290abed1c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f8511dc290abed1c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f8511dc290abed1c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f8511dc290abed1c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f8511dc290abed1c)]
    fn rust_f8511dc290abed1c(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f8511dc290abed1c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f8511dc290abed1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F8511DC290ABED1C,
        GROUP_NAME,
        "count_rust_s_blankline_f8511dc290abed1c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f8511dc290abed1c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f8511dc290abed1c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f8511dc290abed1c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f8511dc290abed1c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f8511dc290abed1c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f8511dc290abed1c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f8511dc290abed1c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f8511dc290abed1c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f8511dc290abed1c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f8511dc290abed1c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f8511dc290abed1c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f8511dc290abed1c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f8511dc290abed1c)]
    fn reference_f8511dc290abed1c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f8511dc290abed1c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1942b523de8ebaf7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1942B523DE8EBAF7,
        GROUP_NAME,
        "count_python_dist_info_metadata_1942b523de8ebaf7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1942b523de8ebaf7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1942b523de8ebaf7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1942b523de8ebaf7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1942b523de8ebaf7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1942b523de8ebaf7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1942b523de8ebaf7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1942b523de8ebaf7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1942b523de8ebaf7)]
    #[bench::space_run(args = (8usize), setup = setup_native_1942b523de8ebaf7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1942b523de8ebaf7)]
    #[bench::alternating(args = (10usize), setup = setup_native_1942b523de8ebaf7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1942b523de8ebaf7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1942b523de8ebaf7)]
    fn native_1942b523de8ebaf7(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1942b523de8ebaf7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1942b523de8ebaf7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1942B523DE8EBAF7,
        GROUP_NAME,
        "count_rust_dist_info_metadata_1942b523de8ebaf7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1942b523de8ebaf7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1942b523de8ebaf7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1942b523de8ebaf7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1942b523de8ebaf7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1942b523de8ebaf7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1942b523de8ebaf7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1942b523de8ebaf7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1942b523de8ebaf7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1942b523de8ebaf7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1942b523de8ebaf7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1942b523de8ebaf7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1942b523de8ebaf7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1942b523de8ebaf7)]
    fn rust_1942b523de8ebaf7(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1942b523de8ebaf7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1942b523de8ebaf7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1942B523DE8EBAF7,
        GROUP_NAME,
        "count_rust_dist_info_metadata_1942b523de8ebaf7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1942b523de8ebaf7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1942b523de8ebaf7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1942b523de8ebaf7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1942b523de8ebaf7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1942b523de8ebaf7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1942b523de8ebaf7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1942b523de8ebaf7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1942b523de8ebaf7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1942b523de8ebaf7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1942b523de8ebaf7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1942b523de8ebaf7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1942b523de8ebaf7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1942b523de8ebaf7)]
    fn reference_1942b523de8ebaf7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1942b523de8ebaf7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_920e433272432c02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_920E433272432C02,
        GROUP_NAME,
        "count_python_s_s_current_module_920e433272432c02"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_920e433272432c02)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_920e433272432c02)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_920e433272432c02)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_920e433272432c02)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_920e433272432c02)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_920e433272432c02)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_920e433272432c02)]
    #[bench::zero_run(args = (7usize), setup = setup_native_920e433272432c02)]
    #[bench::space_run(args = (8usize), setup = setup_native_920e433272432c02)]
    #[bench::newline_run(args = (9usize), setup = setup_native_920e433272432c02)]
    #[bench::alternating(args = (10usize), setup = setup_native_920e433272432c02)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_920e433272432c02)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_920e433272432c02)]
    fn native_920e433272432c02(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_920e433272432c02"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_920e433272432c02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_920E433272432C02,
        GROUP_NAME,
        "count_rust_s_s_current_module_920e433272432c02"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_920e433272432c02)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_920e433272432c02)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_920e433272432c02)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_920e433272432c02)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_920e433272432c02)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_920e433272432c02)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_920e433272432c02)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_920e433272432c02)]
    #[bench::space_run(args = (8usize), setup = setup_rust_920e433272432c02)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_920e433272432c02)]
    #[bench::alternating(args = (10usize), setup = setup_rust_920e433272432c02)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_920e433272432c02)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_920e433272432c02)]
    fn rust_920e433272432c02(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_920e433272432c02"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_920e433272432c02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_920E433272432C02,
        GROUP_NAME,
        "count_rust_s_s_current_module_920e433272432c02"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_920e433272432c02)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_920e433272432c02)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_920e433272432c02)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_920e433272432c02)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_920e433272432c02)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_920e433272432c02)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_920e433272432c02)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_920e433272432c02)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_920e433272432c02)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_920e433272432c02)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_920e433272432c02)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_920e433272432c02)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_920e433272432c02)]
    fn reference_920e433272432c02(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_920e433272432c02"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0b5f7c45656bd48e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0B5F7C45656BD48E,
        GROUP_NAME,
        "count_python_s_from_s_s_0b5f7c45656bd48e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0b5f7c45656bd48e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0b5f7c45656bd48e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0b5f7c45656bd48e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0b5f7c45656bd48e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0b5f7c45656bd48e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0b5f7c45656bd48e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0b5f7c45656bd48e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0b5f7c45656bd48e)]
    #[bench::space_run(args = (8usize), setup = setup_native_0b5f7c45656bd48e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0b5f7c45656bd48e)]
    #[bench::alternating(args = (10usize), setup = setup_native_0b5f7c45656bd48e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0b5f7c45656bd48e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0b5f7c45656bd48e)]
    fn native_0b5f7c45656bd48e(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0b5f7c45656bd48e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0b5f7c45656bd48e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0B5F7C45656BD48E,
        GROUP_NAME,
        "count_rust_s_from_s_s_0b5f7c45656bd48e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0b5f7c45656bd48e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0b5f7c45656bd48e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0b5f7c45656bd48e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0b5f7c45656bd48e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0b5f7c45656bd48e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0b5f7c45656bd48e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0b5f7c45656bd48e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0b5f7c45656bd48e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0b5f7c45656bd48e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0b5f7c45656bd48e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0b5f7c45656bd48e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0b5f7c45656bd48e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0b5f7c45656bd48e)]
    fn rust_0b5f7c45656bd48e(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0b5f7c45656bd48e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0b5f7c45656bd48e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0B5F7C45656BD48E,
        GROUP_NAME,
        "count_rust_s_from_s_s_0b5f7c45656bd48e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0b5f7c45656bd48e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0b5f7c45656bd48e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0b5f7c45656bd48e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0b5f7c45656bd48e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0b5f7c45656bd48e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0b5f7c45656bd48e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0b5f7c45656bd48e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0b5f7c45656bd48e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0b5f7c45656bd48e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0b5f7c45656bd48e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0b5f7c45656bd48e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0b5f7c45656bd48e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0b5f7c45656bd48e)]
    fn reference_0b5f7c45656bd48e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0b5f7c45656bd48e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3b426fc11b4fea4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3B426FC11B4FEA4D,
        GROUP_NAME,
        "count_python_s_import_s_s_3b426fc11b4fea4d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3b426fc11b4fea4d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3b426fc11b4fea4d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3b426fc11b4fea4d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3b426fc11b4fea4d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3b426fc11b4fea4d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3b426fc11b4fea4d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3b426fc11b4fea4d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3b426fc11b4fea4d)]
    #[bench::space_run(args = (8usize), setup = setup_native_3b426fc11b4fea4d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3b426fc11b4fea4d)]
    #[bench::alternating(args = (10usize), setup = setup_native_3b426fc11b4fea4d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3b426fc11b4fea4d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3b426fc11b4fea4d)]
    fn native_3b426fc11b4fea4d(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3b426fc11b4fea4d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3b426fc11b4fea4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3B426FC11B4FEA4D,
        GROUP_NAME,
        "count_rust_s_import_s_s_3b426fc11b4fea4d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3b426fc11b4fea4d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3b426fc11b4fea4d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3b426fc11b4fea4d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3b426fc11b4fea4d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3b426fc11b4fea4d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3b426fc11b4fea4d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3b426fc11b4fea4d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3b426fc11b4fea4d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3b426fc11b4fea4d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3b426fc11b4fea4d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3b426fc11b4fea4d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3b426fc11b4fea4d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3b426fc11b4fea4d)]
    fn rust_3b426fc11b4fea4d(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3b426fc11b4fea4d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3b426fc11b4fea4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3B426FC11B4FEA4D,
        GROUP_NAME,
        "count_rust_s_import_s_s_3b426fc11b4fea4d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3b426fc11b4fea4d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3b426fc11b4fea4d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3b426fc11b4fea4d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3b426fc11b4fea4d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3b426fc11b4fea4d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3b426fc11b4fea4d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3b426fc11b4fea4d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3b426fc11b4fea4d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3b426fc11b4fea4d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3b426fc11b4fea4d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3b426fc11b4fea4d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3b426fc11b4fea4d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3b426fc11b4fea4d)]
    fn reference_3b426fc11b4fea4d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3b426fc11b4fea4d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_90f0620d8c0da208(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_90F0620D8C0DA208,
        GROUP_NAME,
        "count_python_s_s_automodule_s_90f0620d8c0da208"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_90f0620d8c0da208)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_90f0620d8c0da208)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_90f0620d8c0da208)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_90f0620d8c0da208)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_90f0620d8c0da208)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_90f0620d8c0da208)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_90f0620d8c0da208)]
    #[bench::zero_run(args = (7usize), setup = setup_native_90f0620d8c0da208)]
    #[bench::space_run(args = (8usize), setup = setup_native_90f0620d8c0da208)]
    #[bench::newline_run(args = (9usize), setup = setup_native_90f0620d8c0da208)]
    #[bench::alternating(args = (10usize), setup = setup_native_90f0620d8c0da208)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_90f0620d8c0da208)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_90f0620d8c0da208)]
    fn native_90f0620d8c0da208(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_90f0620d8c0da208"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_90f0620d8c0da208(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_90F0620D8C0DA208,
        GROUP_NAME,
        "count_rust_s_s_automodule_s_90f0620d8c0da208"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_90f0620d8c0da208)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_90f0620d8c0da208)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_90f0620d8c0da208)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_90f0620d8c0da208)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_90f0620d8c0da208)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_90f0620d8c0da208)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_90f0620d8c0da208)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_90f0620d8c0da208)]
    #[bench::space_run(args = (8usize), setup = setup_rust_90f0620d8c0da208)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_90f0620d8c0da208)]
    #[bench::alternating(args = (10usize), setup = setup_rust_90f0620d8c0da208)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_90f0620d8c0da208)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_90f0620d8c0da208)]
    fn rust_90f0620d8c0da208(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_90f0620d8c0da208"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_90f0620d8c0da208(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_90F0620D8C0DA208,
        GROUP_NAME,
        "count_rust_s_s_automodule_s_90f0620d8c0da208"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_90f0620d8c0da208)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_90f0620d8c0da208)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_90f0620d8c0da208)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_90f0620d8c0da208)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_90f0620d8c0da208)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_90f0620d8c0da208)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_90f0620d8c0da208)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_90f0620d8c0da208)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_90f0620d8c0da208)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_90f0620d8c0da208)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_90f0620d8c0da208)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_90f0620d8c0da208)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_90f0620d8c0da208)]
    fn reference_90f0620d8c0da208(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_90f0620d8c0da208"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eb63fbc20f974c14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EB63FBC20F974C14,
        GROUP_NAME,
        "count_python_s_toc_s_eb63fbc20f974c14"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eb63fbc20f974c14)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eb63fbc20f974c14)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eb63fbc20f974c14)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eb63fbc20f974c14)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eb63fbc20f974c14)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eb63fbc20f974c14)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eb63fbc20f974c14)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eb63fbc20f974c14)]
    #[bench::space_run(args = (8usize), setup = setup_native_eb63fbc20f974c14)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eb63fbc20f974c14)]
    #[bench::alternating(args = (10usize), setup = setup_native_eb63fbc20f974c14)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eb63fbc20f974c14)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eb63fbc20f974c14)]
    fn native_eb63fbc20f974c14(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eb63fbc20f974c14"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eb63fbc20f974c14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EB63FBC20F974C14,
        GROUP_NAME,
        "count_rust_s_toc_s_eb63fbc20f974c14"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eb63fbc20f974c14)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eb63fbc20f974c14)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eb63fbc20f974c14)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eb63fbc20f974c14)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eb63fbc20f974c14)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eb63fbc20f974c14)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eb63fbc20f974c14)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eb63fbc20f974c14)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eb63fbc20f974c14)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eb63fbc20f974c14)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eb63fbc20f974c14)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eb63fbc20f974c14)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eb63fbc20f974c14)]
    fn rust_eb63fbc20f974c14(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eb63fbc20f974c14"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eb63fbc20f974c14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EB63FBC20F974C14,
        GROUP_NAME,
        "count_rust_s_toc_s_eb63fbc20f974c14"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eb63fbc20f974c14)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eb63fbc20f974c14)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eb63fbc20f974c14)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eb63fbc20f974c14)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eb63fbc20f974c14)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eb63fbc20f974c14)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eb63fbc20f974c14)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eb63fbc20f974c14)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eb63fbc20f974c14)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eb63fbc20f974c14)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eb63fbc20f974c14)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eb63fbc20f974c14)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eb63fbc20f974c14)]
    fn reference_eb63fbc20f974c14(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eb63fbc20f974c14"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5773387214738733(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5773387214738733,
        GROUP_NAME,
        "count_python_s_branch_s_s_5773387214738733"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5773387214738733)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5773387214738733)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5773387214738733)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5773387214738733)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5773387214738733)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5773387214738733)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5773387214738733)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5773387214738733)]
    #[bench::space_run(args = (8usize), setup = setup_native_5773387214738733)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5773387214738733)]
    #[bench::alternating(args = (10usize), setup = setup_native_5773387214738733)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5773387214738733)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5773387214738733)]
    fn native_5773387214738733(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5773387214738733"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5773387214738733(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5773387214738733,
        GROUP_NAME,
        "count_rust_s_branch_s_s_5773387214738733"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5773387214738733)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5773387214738733)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5773387214738733)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5773387214738733)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5773387214738733)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5773387214738733)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5773387214738733)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5773387214738733)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5773387214738733)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5773387214738733)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5773387214738733)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5773387214738733)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5773387214738733)]
    fn rust_5773387214738733(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5773387214738733"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5773387214738733(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5773387214738733,
        GROUP_NAME,
        "count_rust_s_branch_s_s_5773387214738733"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5773387214738733)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5773387214738733)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5773387214738733)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5773387214738733)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5773387214738733)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5773387214738733)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5773387214738733)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5773387214738733)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5773387214738733)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5773387214738733)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5773387214738733)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5773387214738733)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5773387214738733)]
    fn reference_5773387214738733(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5773387214738733"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9aaa855d93df04a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9AAA855D93DF04A1,
        GROUP_NAME,
        "count_python_s_s_s_9aaa855d93df04a1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9aaa855d93df04a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9aaa855d93df04a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9aaa855d93df04a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9aaa855d93df04a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9aaa855d93df04a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9aaa855d93df04a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9aaa855d93df04a1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9aaa855d93df04a1)]
    #[bench::space_run(args = (8usize), setup = setup_native_9aaa855d93df04a1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9aaa855d93df04a1)]
    #[bench::alternating(args = (10usize), setup = setup_native_9aaa855d93df04a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9aaa855d93df04a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9aaa855d93df04a1)]
    fn native_9aaa855d93df04a1(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9aaa855d93df04a1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9aaa855d93df04a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9AAA855D93DF04A1, GROUP_NAME, "count_rust_s_s_s_9aaa855d93df04a1")]
    #[bench::empty(args = (0usize), setup = setup_rust_9aaa855d93df04a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9aaa855d93df04a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9aaa855d93df04a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9aaa855d93df04a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9aaa855d93df04a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9aaa855d93df04a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9aaa855d93df04a1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9aaa855d93df04a1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9aaa855d93df04a1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9aaa855d93df04a1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9aaa855d93df04a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9aaa855d93df04a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9aaa855d93df04a1)]
    fn rust_9aaa855d93df04a1(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9aaa855d93df04a1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9aaa855d93df04a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9AAA855D93DF04A1,
        GROUP_NAME,
        "count_rust_s_s_s_9aaa855d93df04a1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9aaa855d93df04a1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9aaa855d93df04a1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9aaa855d93df04a1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9aaa855d93df04a1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9aaa855d93df04a1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9aaa855d93df04a1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9aaa855d93df04a1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9aaa855d93df04a1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9aaa855d93df04a1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9aaa855d93df04a1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9aaa855d93df04a1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9aaa855d93df04a1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9aaa855d93df04a1)]
    fn reference_9aaa855d93df04a1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9aaa855d93df04a1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_77e21a41084c0aa3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_77E21A41084C0AA3,
        GROUP_NAME,
        "count_python_s_history_s_77e21a41084c0aa3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_77e21a41084c0aa3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_77e21a41084c0aa3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_77e21a41084c0aa3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_77e21a41084c0aa3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_77e21a41084c0aa3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_77e21a41084c0aa3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_77e21a41084c0aa3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_77e21a41084c0aa3)]
    #[bench::space_run(args = (8usize), setup = setup_native_77e21a41084c0aa3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_77e21a41084c0aa3)]
    #[bench::alternating(args = (10usize), setup = setup_native_77e21a41084c0aa3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_77e21a41084c0aa3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_77e21a41084c0aa3)]
    fn native_77e21a41084c0aa3(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_77e21a41084c0aa3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_77e21a41084c0aa3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_77E21A41084C0AA3,
        GROUP_NAME,
        "count_rust_s_history_s_77e21a41084c0aa3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_77e21a41084c0aa3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_77e21a41084c0aa3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_77e21a41084c0aa3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_77e21a41084c0aa3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_77e21a41084c0aa3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_77e21a41084c0aa3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_77e21a41084c0aa3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_77e21a41084c0aa3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_77e21a41084c0aa3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_77e21a41084c0aa3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_77e21a41084c0aa3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_77e21a41084c0aa3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_77e21a41084c0aa3)]
    fn rust_77e21a41084c0aa3(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_77e21a41084c0aa3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_77e21a41084c0aa3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_77E21A41084C0AA3,
        GROUP_NAME,
        "count_rust_s_history_s_77e21a41084c0aa3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_77e21a41084c0aa3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_77e21a41084c0aa3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_77e21a41084c0aa3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_77e21a41084c0aa3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_77e21a41084c0aa3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_77e21a41084c0aa3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_77e21a41084c0aa3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_77e21a41084c0aa3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_77e21a41084c0aa3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_77e21a41084c0aa3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_77e21a41084c0aa3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_77e21a41084c0aa3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_77e21a41084c0aa3)]
    fn reference_77e21a41084c0aa3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_77e21a41084c0aa3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_de95154f73b79876(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DE95154F73B79876,
        GROUP_NAME,
        "count_python_libtool_file_has_no_de95154f73b79876"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_de95154f73b79876)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_de95154f73b79876)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_de95154f73b79876)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_de95154f73b79876)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_de95154f73b79876)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_de95154f73b79876)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_de95154f73b79876)]
    #[bench::zero_run(args = (7usize), setup = setup_native_de95154f73b79876)]
    #[bench::space_run(args = (8usize), setup = setup_native_de95154f73b79876)]
    #[bench::newline_run(args = (9usize), setup = setup_native_de95154f73b79876)]
    #[bench::alternating(args = (10usize), setup = setup_native_de95154f73b79876)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_de95154f73b79876)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_de95154f73b79876)]
    fn native_de95154f73b79876(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_de95154f73b79876"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_de95154f73b79876(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DE95154F73B79876,
        GROUP_NAME,
        "count_rust_libtool_file_has_no_de95154f73b79876"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_de95154f73b79876)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_de95154f73b79876)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_de95154f73b79876)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_de95154f73b79876)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_de95154f73b79876)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_de95154f73b79876)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_de95154f73b79876)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_de95154f73b79876)]
    #[bench::space_run(args = (8usize), setup = setup_rust_de95154f73b79876)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_de95154f73b79876)]
    #[bench::alternating(args = (10usize), setup = setup_rust_de95154f73b79876)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_de95154f73b79876)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_de95154f73b79876)]
    fn rust_de95154f73b79876(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_de95154f73b79876"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_de95154f73b79876(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DE95154F73B79876,
        GROUP_NAME,
        "count_rust_libtool_file_has_no_de95154f73b79876"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_de95154f73b79876)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_de95154f73b79876)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_de95154f73b79876)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_de95154f73b79876)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_de95154f73b79876)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_de95154f73b79876)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_de95154f73b79876)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_de95154f73b79876)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_de95154f73b79876)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_de95154f73b79876)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_de95154f73b79876)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_de95154f73b79876)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_de95154f73b79876)]
    fn reference_de95154f73b79876(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_de95154f73b79876"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1b7a728079389349(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1B7A728079389349,
        GROUP_NAME,
        "count_python_s_coding_s_w_1b7a728079389349"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1b7a728079389349)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1b7a728079389349)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1b7a728079389349)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1b7a728079389349)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1b7a728079389349)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1b7a728079389349)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1b7a728079389349)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1b7a728079389349)]
    #[bench::space_run(args = (8usize), setup = setup_native_1b7a728079389349)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1b7a728079389349)]
    #[bench::alternating(args = (10usize), setup = setup_native_1b7a728079389349)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1b7a728079389349)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1b7a728079389349)]
    fn native_1b7a728079389349(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1b7a728079389349"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b7a728079389349(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1B7A728079389349,
        GROUP_NAME,
        "count_rust_s_coding_s_w_1b7a728079389349"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1b7a728079389349)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b7a728079389349)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b7a728079389349)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b7a728079389349)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b7a728079389349)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b7a728079389349)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b7a728079389349)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b7a728079389349)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b7a728079389349)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b7a728079389349)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b7a728079389349)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b7a728079389349)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b7a728079389349)]
    fn rust_1b7a728079389349(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b7a728079389349"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b7a728079389349(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B7A728079389349,
        GROUP_NAME,
        "count_rust_s_coding_s_w_1b7a728079389349"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b7a728079389349)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b7a728079389349)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b7a728079389349)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b7a728079389349)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b7a728079389349)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b7a728079389349)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b7a728079389349)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b7a728079389349)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b7a728079389349)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b7a728079389349)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b7a728079389349)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b7a728079389349)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b7a728079389349)]
    fn reference_1b7a728079389349(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b7a728079389349"
        );
        std::hint::black_box(result)
    }
    fn setup_native_abbdede1eb34db4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ABBDEDE1EB34DB4F,
        GROUP_NAME,
        "count_python_s_s_abbdede1eb34db4f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_abbdede1eb34db4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_abbdede1eb34db4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_abbdede1eb34db4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_abbdede1eb34db4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_abbdede1eb34db4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_abbdede1eb34db4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_abbdede1eb34db4f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_abbdede1eb34db4f)]
    #[bench::space_run(args = (8usize), setup = setup_native_abbdede1eb34db4f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_abbdede1eb34db4f)]
    #[bench::alternating(args = (10usize), setup = setup_native_abbdede1eb34db4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_abbdede1eb34db4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_abbdede1eb34db4f)]
    fn native_abbdede1eb34db4f(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_abbdede1eb34db4f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_abbdede1eb34db4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_ABBDEDE1EB34DB4F, GROUP_NAME, "count_rust_s_s_abbdede1eb34db4f")]
    #[bench::empty(args = (0usize), setup = setup_rust_abbdede1eb34db4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_abbdede1eb34db4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_abbdede1eb34db4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_abbdede1eb34db4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_abbdede1eb34db4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_abbdede1eb34db4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_abbdede1eb34db4f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_abbdede1eb34db4f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_abbdede1eb34db4f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_abbdede1eb34db4f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_abbdede1eb34db4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_abbdede1eb34db4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_abbdede1eb34db4f)]
    fn rust_abbdede1eb34db4f(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_abbdede1eb34db4f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_abbdede1eb34db4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ABBDEDE1EB34DB4F,
        GROUP_NAME,
        "count_rust_s_s_abbdede1eb34db4f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_abbdede1eb34db4f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_abbdede1eb34db4f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_abbdede1eb34db4f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_abbdede1eb34db4f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_abbdede1eb34db4f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_abbdede1eb34db4f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_abbdede1eb34db4f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_abbdede1eb34db4f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_abbdede1eb34db4f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_abbdede1eb34db4f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_abbdede1eb34db4f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_abbdede1eb34db4f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_abbdede1eb34db4f)]
    fn reference_abbdede1eb34db4f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_abbdede1eb34db4f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4bca243e67331c6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4BCA243E67331C6A,
        GROUP_NAME,
        "count_python_s_s_no_entries_4bca243e67331c6a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4bca243e67331c6a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4bca243e67331c6a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4bca243e67331c6a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4bca243e67331c6a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4bca243e67331c6a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4bca243e67331c6a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4bca243e67331c6a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4bca243e67331c6a)]
    #[bench::space_run(args = (8usize), setup = setup_native_4bca243e67331c6a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4bca243e67331c6a)]
    #[bench::alternating(args = (10usize), setup = setup_native_4bca243e67331c6a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4bca243e67331c6a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4bca243e67331c6a)]
    fn native_4bca243e67331c6a(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4bca243e67331c6a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4bca243e67331c6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4BCA243E67331C6A,
        GROUP_NAME,
        "count_rust_s_s_no_entries_4bca243e67331c6a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4bca243e67331c6a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4bca243e67331c6a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4bca243e67331c6a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4bca243e67331c6a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4bca243e67331c6a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4bca243e67331c6a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4bca243e67331c6a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4bca243e67331c6a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4bca243e67331c6a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4bca243e67331c6a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4bca243e67331c6a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4bca243e67331c6a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4bca243e67331c6a)]
    fn rust_4bca243e67331c6a(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4bca243e67331c6a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4bca243e67331c6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4BCA243E67331C6A,
        GROUP_NAME,
        "count_rust_s_s_no_entries_4bca243e67331c6a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4bca243e67331c6a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4bca243e67331c6a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4bca243e67331c6a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4bca243e67331c6a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4bca243e67331c6a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4bca243e67331c6a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4bca243e67331c6a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4bca243e67331c6a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4bca243e67331c6a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4bca243e67331c6a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4bca243e67331c6a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4bca243e67331c6a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4bca243e67331c6a)]
    fn reference_4bca243e67331c6a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4bca243e67331c6a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a3d70addbf5657c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A3D70ADDBF5657C8,
        GROUP_NAME,
        "count_python_s_include_system_site_a3d70addbf5657c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a3d70addbf5657c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a3d70addbf5657c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a3d70addbf5657c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a3d70addbf5657c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a3d70addbf5657c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a3d70addbf5657c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a3d70addbf5657c8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a3d70addbf5657c8)]
    #[bench::space_run(args = (8usize), setup = setup_native_a3d70addbf5657c8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a3d70addbf5657c8)]
    #[bench::alternating(args = (10usize), setup = setup_native_a3d70addbf5657c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a3d70addbf5657c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a3d70addbf5657c8)]
    fn native_a3d70addbf5657c8(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a3d70addbf5657c8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a3d70addbf5657c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A3D70ADDBF5657C8,
        GROUP_NAME,
        "count_rust_s_include_system_site_a3d70addbf5657c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a3d70addbf5657c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a3d70addbf5657c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a3d70addbf5657c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a3d70addbf5657c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a3d70addbf5657c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a3d70addbf5657c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a3d70addbf5657c8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a3d70addbf5657c8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a3d70addbf5657c8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a3d70addbf5657c8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a3d70addbf5657c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a3d70addbf5657c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a3d70addbf5657c8)]
    fn rust_a3d70addbf5657c8(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a3d70addbf5657c8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a3d70addbf5657c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A3D70ADDBF5657C8,
        GROUP_NAME,
        "count_rust_s_include_system_site_a3d70addbf5657c8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a3d70addbf5657c8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a3d70addbf5657c8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a3d70addbf5657c8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a3d70addbf5657c8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a3d70addbf5657c8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a3d70addbf5657c8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a3d70addbf5657c8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a3d70addbf5657c8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a3d70addbf5657c8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a3d70addbf5657c8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a3d70addbf5657c8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a3d70addbf5657c8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a3d70addbf5657c8)]
    fn reference_a3d70addbf5657c8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a3d70addbf5657c8"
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
                criterion::BenchmarkId::new(NATIVE_A44EFB02EBE5044E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a44efb02ebe5044e(regime);
                    bencher.iter(|| native_a44efb02ebe5044e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A44EFB02EBE5044E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a44efb02ebe5044e(regime);
                    bencher.iter(|| rust_a44efb02ebe5044e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A44EFB02EBE5044E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a44efb02ebe5044e(regime);
                    bencher.iter(|| reference_a44efb02ebe5044e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D0F93C8272B182CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d0f93c8272b182ce(regime);
                    bencher.iter(|| native_d0f93c8272b182ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D0F93C8272B182CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d0f93c8272b182ce(regime);
                    bencher.iter(|| rust_d0f93c8272b182ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D0F93C8272B182CE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d0f93c8272b182ce(regime);
                    bencher.iter(|| reference_d0f93c8272b182ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E73B46D56D726643.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e73b46d56d726643(regime);
                    bencher.iter(|| native_e73b46d56d726643(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E73B46D56D726643.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e73b46d56d726643(regime);
                    bencher.iter(|| rust_e73b46d56d726643(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E73B46D56D726643.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e73b46d56d726643(regime);
                    bencher.iter(|| reference_e73b46d56d726643(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_27BAA0140D6BBC34.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_27baa0140d6bbc34(regime);
                    bencher.iter(|| native_27baa0140d6bbc34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_27BAA0140D6BBC34.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_27baa0140d6bbc34(regime);
                    bencher.iter(|| rust_27baa0140d6bbc34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_27BAA0140D6BBC34.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_27baa0140d6bbc34(regime);
                    bencher.iter(|| reference_27baa0140d6bbc34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F1B85357E665CA80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f1b85357e665ca80(regime);
                    bencher.iter(|| native_f1b85357e665ca80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F1B85357E665CA80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f1b85357e665ca80(regime);
                    bencher.iter(|| rust_f1b85357e665ca80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F1B85357E665CA80.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f1b85357e665ca80(regime);
                    bencher.iter(|| reference_f1b85357e665ca80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_570D898154C6E861.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_570d898154c6e861(regime);
                    bencher.iter(|| native_570d898154c6e861(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_570D898154C6E861.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_570d898154c6e861(regime);
                    bencher.iter(|| rust_570d898154c6e861(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_570D898154C6E861.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_570d898154c6e861(regime);
                    bencher.iter(|| reference_570d898154c6e861(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3B5696F737EAA643.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3b5696f737eaa643(regime);
                    bencher.iter(|| native_3b5696f737eaa643(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3B5696F737EAA643.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3b5696f737eaa643(regime);
                    bencher.iter(|| rust_3b5696f737eaa643(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3B5696F737EAA643.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3b5696f737eaa643(regime);
                    bencher.iter(|| reference_3b5696f737eaa643(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_68B60CA43CF8DFB0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_68b60ca43cf8dfb0(regime);
                    bencher.iter(|| native_68b60ca43cf8dfb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_68B60CA43CF8DFB0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_68b60ca43cf8dfb0(regime);
                    bencher.iter(|| rust_68b60ca43cf8dfb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_68B60CA43CF8DFB0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_68b60ca43cf8dfb0(regime);
                    bencher.iter(|| reference_68b60ca43cf8dfb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E63705139AE3D77E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e63705139ae3d77e(regime);
                    bencher.iter(|| native_e63705139ae3d77e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E63705139AE3D77E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e63705139ae3d77e(regime);
                    bencher.iter(|| rust_e63705139ae3d77e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E63705139AE3D77E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e63705139ae3d77e(regime);
                    bencher.iter(|| reference_e63705139ae3d77e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3520F5DCF23496DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3520f5dcf23496de(regime);
                    bencher.iter(|| native_3520f5dcf23496de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3520F5DCF23496DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3520f5dcf23496de(regime);
                    bencher.iter(|| rust_3520f5dcf23496de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3520F5DCF23496DE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3520f5dcf23496de(regime);
                    bencher.iter(|| reference_3520f5dcf23496de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3275C85793EDAEE5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3275c85793edaee5(regime);
                    bencher.iter(|| rust_3275c85793edaee5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3275C85793EDAEE5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3275c85793edaee5(regime);
                    bencher.iter(|| reference_3275c85793edaee5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BBCBC1AB2B89DBC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bbcbc1ab2b89dbc7(regime);
                    bencher.iter(|| native_bbcbc1ab2b89dbc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BBCBC1AB2B89DBC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bbcbc1ab2b89dbc7(regime);
                    bencher.iter(|| rust_bbcbc1ab2b89dbc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BBCBC1AB2B89DBC7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bbcbc1ab2b89dbc7(regime);
                    bencher.iter(|| reference_bbcbc1ab2b89dbc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_26DB38DAF24B16AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_26db38daf24b16aa(regime);
                    bencher.iter(|| native_26db38daf24b16aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_26DB38DAF24B16AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_26db38daf24b16aa(regime);
                    bencher.iter(|| rust_26db38daf24b16aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_26DB38DAF24B16AA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_26db38daf24b16aa(regime);
                    bencher.iter(|| reference_26db38daf24b16aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_158018B5D5A45D9E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_158018b5d5a45d9e(regime);
                    bencher.iter(|| native_158018b5d5a45d9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_158018B5D5A45D9E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_158018b5d5a45d9e(regime);
                    bencher.iter(|| rust_158018b5d5a45d9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_158018B5D5A45D9E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_158018b5d5a45d9e(regime);
                    bencher.iter(|| reference_158018b5d5a45d9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EC30F34D19EF62BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ec30f34d19ef62bb(regime);
                    bencher.iter(|| native_ec30f34d19ef62bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC30F34D19EF62BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec30f34d19ef62bb(regime);
                    bencher.iter(|| rust_ec30f34d19ef62bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC30F34D19EF62BB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec30f34d19ef62bb(regime);
                    bencher.iter(|| reference_ec30f34d19ef62bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9956772E4A39B5F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9956772e4a39b5f4(regime);
                    bencher.iter(|| native_9956772e4a39b5f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9956772E4A39B5F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9956772e4a39b5f4(regime);
                    bencher.iter(|| rust_9956772e4a39b5f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9956772E4A39B5F4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9956772e4a39b5f4(regime);
                    bencher.iter(|| reference_9956772e4a39b5f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1D3875E5E3FD1A22.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1d3875e5e3fd1a22(regime);
                    bencher.iter(|| native_1d3875e5e3fd1a22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1D3875E5E3FD1A22.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1d3875e5e3fd1a22(regime);
                    bencher.iter(|| rust_1d3875e5e3fd1a22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1D3875E5E3FD1A22.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1d3875e5e3fd1a22(regime);
                    bencher.iter(|| reference_1d3875e5e3fd1a22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F8511DC290ABED1C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f8511dc290abed1c(regime);
                    bencher.iter(|| native_f8511dc290abed1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F8511DC290ABED1C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f8511dc290abed1c(regime);
                    bencher.iter(|| rust_f8511dc290abed1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F8511DC290ABED1C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f8511dc290abed1c(regime);
                    bencher.iter(|| reference_f8511dc290abed1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1942B523DE8EBAF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1942b523de8ebaf7(regime);
                    bencher.iter(|| native_1942b523de8ebaf7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1942B523DE8EBAF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1942b523de8ebaf7(regime);
                    bencher.iter(|| rust_1942b523de8ebaf7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1942B523DE8EBAF7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1942b523de8ebaf7(regime);
                    bencher.iter(|| reference_1942b523de8ebaf7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_920E433272432C02.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_920e433272432c02(regime);
                    bencher.iter(|| native_920e433272432c02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_920E433272432C02.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_920e433272432c02(regime);
                    bencher.iter(|| rust_920e433272432c02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_920E433272432C02.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_920e433272432c02(regime);
                    bencher.iter(|| reference_920e433272432c02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0B5F7C45656BD48E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0b5f7c45656bd48e(regime);
                    bencher.iter(|| native_0b5f7c45656bd48e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0B5F7C45656BD48E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0b5f7c45656bd48e(regime);
                    bencher.iter(|| rust_0b5f7c45656bd48e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0B5F7C45656BD48E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0b5f7c45656bd48e(regime);
                    bencher.iter(|| reference_0b5f7c45656bd48e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3B426FC11B4FEA4D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3b426fc11b4fea4d(regime);
                    bencher.iter(|| native_3b426fc11b4fea4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3B426FC11B4FEA4D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3b426fc11b4fea4d(regime);
                    bencher.iter(|| rust_3b426fc11b4fea4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3B426FC11B4FEA4D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3b426fc11b4fea4d(regime);
                    bencher.iter(|| reference_3b426fc11b4fea4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_90F0620D8C0DA208.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_90f0620d8c0da208(regime);
                    bencher.iter(|| native_90f0620d8c0da208(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_90F0620D8C0DA208.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_90f0620d8c0da208(regime);
                    bencher.iter(|| rust_90f0620d8c0da208(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_90F0620D8C0DA208.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_90f0620d8c0da208(regime);
                    bencher.iter(|| reference_90f0620d8c0da208(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EB63FBC20F974C14.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eb63fbc20f974c14(regime);
                    bencher.iter(|| native_eb63fbc20f974c14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EB63FBC20F974C14.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eb63fbc20f974c14(regime);
                    bencher.iter(|| rust_eb63fbc20f974c14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EB63FBC20F974C14.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eb63fbc20f974c14(regime);
                    bencher.iter(|| reference_eb63fbc20f974c14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5773387214738733.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5773387214738733(regime);
                    bencher.iter(|| native_5773387214738733(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5773387214738733.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5773387214738733(regime);
                    bencher.iter(|| rust_5773387214738733(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5773387214738733.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5773387214738733(regime);
                    bencher.iter(|| reference_5773387214738733(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9AAA855D93DF04A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9aaa855d93df04a1(regime);
                    bencher.iter(|| native_9aaa855d93df04a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9AAA855D93DF04A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9aaa855d93df04a1(regime);
                    bencher.iter(|| rust_9aaa855d93df04a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9AAA855D93DF04A1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9aaa855d93df04a1(regime);
                    bencher.iter(|| reference_9aaa855d93df04a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_77E21A41084C0AA3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_77e21a41084c0aa3(regime);
                    bencher.iter(|| native_77e21a41084c0aa3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_77E21A41084C0AA3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_77e21a41084c0aa3(regime);
                    bencher.iter(|| rust_77e21a41084c0aa3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_77E21A41084C0AA3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_77e21a41084c0aa3(regime);
                    bencher.iter(|| reference_77e21a41084c0aa3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DE95154F73B79876.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_de95154f73b79876(regime);
                    bencher.iter(|| native_de95154f73b79876(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DE95154F73B79876.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_de95154f73b79876(regime);
                    bencher.iter(|| rust_de95154f73b79876(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DE95154F73B79876.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_de95154f73b79876(regime);
                    bencher.iter(|| reference_de95154f73b79876(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1B7A728079389349.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1b7a728079389349(regime);
                    bencher.iter(|| native_1b7a728079389349(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B7A728079389349.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b7a728079389349(regime);
                    bencher.iter(|| rust_1b7a728079389349(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B7A728079389349.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b7a728079389349(regime);
                    bencher.iter(|| reference_1b7a728079389349(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ABBDEDE1EB34DB4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_abbdede1eb34db4f(regime);
                    bencher.iter(|| native_abbdede1eb34db4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ABBDEDE1EB34DB4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_abbdede1eb34db4f(regime);
                    bencher.iter(|| rust_abbdede1eb34db4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ABBDEDE1EB34DB4F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_abbdede1eb34db4f(regime);
                    bencher.iter(|| reference_abbdede1eb34db4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4BCA243E67331C6A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4bca243e67331c6a(regime);
                    bencher.iter(|| native_4bca243e67331c6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4BCA243E67331C6A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4bca243e67331c6a(regime);
                    bencher.iter(|| rust_4bca243e67331c6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4BCA243E67331C6A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4bca243e67331c6a(regime);
                    bencher.iter(|| reference_4bca243e67331c6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A3D70ADDBF5657C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a3d70addbf5657c8(regime);
                    bencher.iter(|| native_a3d70addbf5657c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A3D70ADDBF5657C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a3d70addbf5657c8(regime);
                    bencher.iter(|| rust_a3d70addbf5657c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A3D70ADDBF5657C8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a3d70addbf5657c8(regime);
                    bencher.iter(|| reference_a3d70addbf5657c8(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_A44EFB02EBE5044E , RUST_A44EFB02EBE5044E , REFERENCE_A44EFB02EBE5044E , NATIVE_D0F93C8272B182CE , RUST_D0F93C8272B182CE , REFERENCE_D0F93C8272B182CE , NATIVE_E73B46D56D726643 , RUST_E73B46D56D726643 , REFERENCE_E73B46D56D726643 , NATIVE_27BAA0140D6BBC34 , RUST_27BAA0140D6BBC34 , REFERENCE_27BAA0140D6BBC34 , NATIVE_F1B85357E665CA80 , RUST_F1B85357E665CA80 , REFERENCE_F1B85357E665CA80 , NATIVE_570D898154C6E861 , RUST_570D898154C6E861 , REFERENCE_570D898154C6E861 , NATIVE_3B5696F737EAA643 , RUST_3B5696F737EAA643 , REFERENCE_3B5696F737EAA643 , NATIVE_68B60CA43CF8DFB0 , RUST_68B60CA43CF8DFB0 , REFERENCE_68B60CA43CF8DFB0 , NATIVE_E63705139AE3D77E , RUST_E63705139AE3D77E , REFERENCE_E63705139AE3D77E , NATIVE_3520F5DCF23496DE , RUST_3520F5DCF23496DE , REFERENCE_3520F5DCF23496DE , RUST_3275C85793EDAEE5 , REFERENCE_3275C85793EDAEE5 , NATIVE_BBCBC1AB2B89DBC7 , RUST_BBCBC1AB2B89DBC7 , REFERENCE_BBCBC1AB2B89DBC7 , NATIVE_26DB38DAF24B16AA , RUST_26DB38DAF24B16AA , REFERENCE_26DB38DAF24B16AA , NATIVE_158018B5D5A45D9E , RUST_158018B5D5A45D9E , REFERENCE_158018B5D5A45D9E , NATIVE_EC30F34D19EF62BB , RUST_EC30F34D19EF62BB , REFERENCE_EC30F34D19EF62BB , NATIVE_9956772E4A39B5F4 , RUST_9956772E4A39B5F4 , REFERENCE_9956772E4A39B5F4 , NATIVE_1D3875E5E3FD1A22 , RUST_1D3875E5E3FD1A22 , REFERENCE_1D3875E5E3FD1A22 , NATIVE_F8511DC290ABED1C , RUST_F8511DC290ABED1C , REFERENCE_F8511DC290ABED1C , NATIVE_1942B523DE8EBAF7 , RUST_1942B523DE8EBAF7 , REFERENCE_1942B523DE8EBAF7 , NATIVE_920E433272432C02 , RUST_920E433272432C02 , REFERENCE_920E433272432C02 , NATIVE_0B5F7C45656BD48E , RUST_0B5F7C45656BD48E , REFERENCE_0B5F7C45656BD48E , NATIVE_3B426FC11B4FEA4D , RUST_3B426FC11B4FEA4D , REFERENCE_3B426FC11B4FEA4D , NATIVE_90F0620D8C0DA208 , RUST_90F0620D8C0DA208 , REFERENCE_90F0620D8C0DA208 , NATIVE_EB63FBC20F974C14 , RUST_EB63FBC20F974C14 , REFERENCE_EB63FBC20F974C14 , NATIVE_5773387214738733 , RUST_5773387214738733 , REFERENCE_5773387214738733 , NATIVE_9AAA855D93DF04A1 , RUST_9AAA855D93DF04A1 , REFERENCE_9AAA855D93DF04A1 , NATIVE_77E21A41084C0AA3 , RUST_77E21A41084C0AA3 , REFERENCE_77E21A41084C0AA3 , NATIVE_DE95154F73B79876 , RUST_DE95154F73B79876 , REFERENCE_DE95154F73B79876 , NATIVE_1B7A728079389349 , RUST_1B7A728079389349 , REFERENCE_1B7A728079389349 , NATIVE_ABBDEDE1EB34DB4F , RUST_ABBDEDE1EB34DB4F , REFERENCE_ABBDEDE1EB34DB4F , NATIVE_4BCA243E67331C6A , RUST_4BCA243E67331C6A , REFERENCE_4BCA243E67331C6A , NATIVE_A3D70ADDBF5657C8 , RUST_A3D70ADDBF5657C8 , REFERENCE_A3D70ADDBF5657C8] , } , } ,);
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
