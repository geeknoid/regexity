//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_class_ascii_000";
regexity::regex!(Native0, "([.,!?()])", dialect = Python);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "([.,!?()])", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "([!-\\-/:-@\\[-`{-~])", dialect = Python);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "([!-\\-/:-@\\[-`{-~])", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "([?:.%\\\\])", dialect = Python);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "([?:.%\\\\])", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "([\\\\.^$*+?\\(\\){}\\[\\]|])", dialect = Python);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "([\\\\.^$*+?\\(\\){}\\[\\]|])", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "(\\[|\\]|\\.)", dialect = Python);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(\\[|\\]|\\.)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "([{}\\[\\],:])", dialect = Python);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "([{}\\[\\],:])", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "(%|_|\\$|#|&)", dialect = Python);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(%|_|\\$|#|&)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "([\\\"\\\\])", dialect = Python);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "([\\\"\\\\])", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "([0-9])([A-Z])", dialect = Python);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "([0-9])([A-Z])", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "([a-z])([0-9])", dialect = Python);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "([a-z])([0-9])", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "([a-z])'([A-Z])", dialect = Python);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "([a-z])'([A-Z])", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "[Ss]parse", dialect = Python);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "[Ss]parse", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "[/\\\\]Domain[/\\\\]", dialect = Python);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "[/\\\\]Domain[/\\\\]", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "%([0-9a-fA-F][0-9a-fA-F])", dialect = Python);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "%([0-9a-fA-F][0-9a-fA-F])", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\\\([\\\\\"'])", dialect = Python);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\\\([\\\\\"'])", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "(?i)_(x)", dialect = Python);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "(?i)_(x)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "td([Dm])", dialect = Python);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "td([Dm])", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "## Phase Boundary \\(v3\\.9\\.(2|4)\\)",
    dialect = Python
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "## Phase Boundary \\(v3\\.9\\.(2|4)\\)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "<[a-zA-Z]", dialect = Python);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "<[a-zA-Z]", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "&[a-zA-Z#]", dialect = Python);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "&[a-zA-Z#]", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "</[a-zA-Z]", dialect = Python);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "</[a-zA-Z]", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "Enforcement \\(v3\\.9\\.(?:2|4)\\)",
    dialect = Python
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "Enforcement \\(v3\\.9\\.(?:2|4)\\)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "\n        \\[                                 # [\n        (?P<header>.+)                     # very permissive!\n        \\]                                 # ]\n        ",
    dialect = Python
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "\n        \\[                                 # [\n        (?P<header>.+)                     # very permissive!\n        \\]                                 # ]\n        ",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "[\\x00-\\x08\\x0a-\\x1f\\x7f]", dialect = Python);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "[\\x00-\\x08\\x0a-\\x1f\\x7f]", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "[\\x00\\x01\\x02\\x03\\x04\\x05\\x06\\x07\\x08\\x0b\\x0c\\x0e\\x0f\\x10\\x11\\x12\\x13\\x14\\x15\\x16\\x17\\x18\\x19\\x1a\\x1b\\x1c\\x1d\\x1e\\x1f]",
    dialect = Python
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "[\\x00\\x01\\x02\\x03\\x04\\x05\\x06\\x07\\x08\\x0b\\x0c\\x0e\\x0f\\x10\\x11\\x12\\x13\\x14\\x15\\x16\\x17\\x18\\x19\\x1a\\x1b\\x1c\\x1d\\x1e\\x1f]",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "[\\[\\^\\\\\\-\\]]", dialect = Python);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "[\\[\\^\\\\\\-\\]]", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "[\\x00-\\x1F\\x7F]", dialect = Python);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "[\\x00-\\x1F\\x7F]", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "[ \\(\\)<>@,;:\\\\\"/\\[\\]\\?=]",
    dialect = Python
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "[ \\(\\)<>@,;:\\\\\"/\\[\\]\\?=]", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "[ $`!*@\"\\\\\\r\\n\\t]", dialect = Python);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "[ $`!*@\"\\\\\\r\\n\\t]", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "[\\t\\n\\r\\f ;]", dialect = Python);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "[\\t\\n\\r\\f ;]", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "[.\\-]", dialect = Python);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "[.\\-]", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "[\\._-]", dialect = Python);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "[\\._-]", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2312usize,
        id: "181ca8462013dc77",
        pattern: "([.,!?()])",
        engine: "Python regex",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/models/blenderbot_small/tokenization_blenderbot_small.py#L111",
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
        index: 2280usize,
        id: "260df3f49630f2ef",
        pattern: "([!-\\-/:-@\\[-`{-~])",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/util/rst.py#L29",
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
        index: 2355usize,
        id: "483e2a09ba4df48a",
        pattern: "([?:.%\\\\])",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/_pyrepl/pager.py#L61",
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
        index: 2405usize,
        id: "51d179c9693f5159",
        pattern: "([\\\\.^$*+?\\(\\){}\\[\\]|])",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/_strptime.py#L463",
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
        index: 2693usize,
        id: "84a9b484af5fc4e4",
        pattern: "(\\[|\\]|\\.)",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/dialects/mssql/base.py#L3038",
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
        index: 15317usize,
        id: "94e8000a32b1c232",
        pattern: "([{}\\[\\],:])",
        engine: "Python re",
        url: "https://github.com/TensorLink-AI/cascade/blob/b42211582307de0a4e5877b11ff80146b592db6a/cascade/interface/dedup.py#L121",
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
        index: 525usize,
        id: "cc23f03441eae815",
        pattern: "(%|_|\\$|#|&)",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/core/magic.py#L58",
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
        index: 2392usize,
        id: "d64706e5318ff580",
        pattern: "([\\\"\\\\])",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/http/cookiejar.py#L435",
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
        index: 2324usize,
        id: "0825e61a750d0c7d",
        pattern: "([0-9])([A-Z])",
        engine: "Python re",
        url: "https://github.com/pydantic/pydantic/blob/952c239fadf1f64e5d29cbf15d1696548d8ac53c/pydantic/alias_generators.py#L57",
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
        index: 2561usize,
        id: "7aae7b57e53ff7fd",
        pattern: "([a-z])([0-9])",
        engine: "Python re",
        url: "https://github.com/pydantic/pydantic/blob/952c239fadf1f64e5d29cbf15d1696548d8ac53c/pydantic/alias_generators.py#L59",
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
        index: 2560usize,
        id: "13f83f66c3a03260",
        pattern: "([a-z])'([A-Z])",
        engine: "Python re",
        url: "https://github.com/django/django/blob/0b40210e4808937a7c0922e8b7502bff4752faa3/django/template/defaultfilters.py#L301",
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
        index: 5606usize,
        id: "5be3f6aeb154a492",
        pattern: "[Ss]parse",
        engine: "Python re",
        url: "https://github.com/scikit-learn/scikit-learn/blob/a456b324bc68cf86ef4394f36debe83d829fb124/sklearn/utils/estimator_checks.py#L1646",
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
        index: 15490usize,
        id: "368cc7cd35af8963",
        pattern: "[/\\\\]Domain[/\\\\]",
        engine: "Python re",
        url: "https://github.com/causa-prima/mahl/blob/a60fe83defa9c0aca85ee8a990cc1e97c5bd896f/.claude/hooks/checks/primitives.py#L45",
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
        index: 359usize,
        id: "0de2f10d96666de3",
        pattern: "%([0-9a-fA-F][0-9a-fA-F])",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/http/cookiejar.py#L676",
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
        index: 7484usize,
        id: "063d05036b4e4b05",
        pattern: "\\\\([\\\\\"'])",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/YoutubeDL.py#L2254",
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
        index: 1585usize,
        id: "1981a80926a75776",
        pattern: "(?i)_(x)",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/_internal/_powershell/_clixml.py#L16",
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
        index: 13801usize,
        id: "b11c4c2e3e4c6fd5",
        pattern: "td([Dm])",
        engine: "Python re",
        url: "https://github.com/pandas-dev/pandas/blob/6eba694f5d8555717aea3acca35869537ba4856b/pandas/core/interchange/from_dataframe.py#L416",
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
        index: 15510usize,
        id: "37dc61a36d0446fa",
        pattern: "## Phase Boundary \\(v3\\.9\\.(2|4)\\)",
        engine: "Python re",
        url: "https://github.com/cyl-0411/cyl0411-skills/blob/427497352c9092b95a1aeab3e6b06e5074598c26/academic-research-suite/ars/scripts/check_v3_9_2_phase_boundary.py#L113",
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
        index: 4314usize,
        id: "85d986fc2cff64e7",
        pattern: "<[a-zA-Z]",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/html/parser.py#L30",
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
        index: 444usize,
        id: "abc0cd6243a44b46",
        pattern: "&[a-zA-Z#]",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/html/parser.py#L23",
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
        index: 4279usize,
        id: "dacf4cf4f921b33c",
        pattern: "</[a-zA-Z]",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/html/parser.py#L31",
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
        index: 15511usize,
        id: "3dc8a5e909fa32ea",
        pattern: "Enforcement \\(v3\\.9\\.(?:2|4)\\)",
        engine: "Python re",
        url: "https://github.com/cyl-0411/cyl0411-skills/blob/427497352c9092b95a1aeab3e6b06e5074598c26/academic-research-suite/ars/scripts/check_v3_9_2_phase_boundary.py#L114",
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
        index: 31usize,
        id: "f4b6e1d094e9c040",
        pattern: "\n        \\[                                 # [\n        (?P<header>.+)                     # very permissive!\n        \\]                                 # ]\n        ",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/configparser.py#L642",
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
        index: 5803usize,
        id: "0a027a7ebf7d570a",
        pattern: "[\\x00-\\x08\\x0a-\\x1f\\x7f]",
        engine: "Python re",
        url: "https://github.com/aio-libs/aiohttp/blob/eb38b3cad06db0111bcfc637fae5bc6dfaa88ae9/aiohttp/http_parser.py#L86",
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
        index: 15518usize,
        id: "19bbf96f084fa2c5",
        pattern: "[\\x00\\x01\\x02\\x03\\x04\\x05\\x06\\x07\\x08\\x0b\\x0c\\x0e\\x0f\\x10\\x11\\x12\\x13\\x14\\x15\\x16\\x17\\x18\\x19\\x1a\\x1b\\x1c\\x1d\\x1e\\x1f]",
        engine: "Python re",
        url: "https://github.com/jlkazdan/KoyejoLab-SPA/blob/81f341a4de1ff75ee8358ba69962ca9915695847/.conda/lib/python3.10/plistlib.py#L117",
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
        index: 5644usize,
        id: "1c306e4dc11827a4",
        pattern: "[\\[\\^\\\\\\-\\]]",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/pygments/regexopt.py#L17",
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
        index: 5809usize,
        id: "2b50bb17986bd68a",
        pattern: "[\\x00-\\x1F\\x7F]",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/cookies.py#L1213",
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
        index: 5295usize,
        id: "3185b9d3d9de62bc",
        pattern: "[ \\(\\)<>@,;:\\\\\"/\\[\\]\\?=]",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/email/message.py#L26",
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
        index: 5287usize,
        id: "34e4e26460aee1f6",
        pattern: "[ $`!*@\"\\\\\\r\\n\\t]",
        engine: "Python re",
        url: "https://github.com/python-poetry/poetry/blob/5370f1397073fb885f2ad80816d03fc07c81c978/src/poetry/utils/env/env_manager.py#L641",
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
        index: 5758usize,
        id: "60e235f5b81d621c",
        pattern: "[\\t\\n\\r\\f ;]",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/html/parser.py#L258",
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
        index: 15401usize,
        id: "70af2f75b45ef25e",
        pattern: "[.\\-]",
        engine: "Python re",
        url: "https://github.com/Rohit685/passwordmanager/blob/11ac4c9bb0ab85039260153eb2a992a792fe0d4c/env/Lib/site-packages/sqlalchemy/dialects/mssql/pyodbc.py#L549",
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
        index: 15136usize,
        id: "7e16d9439d4f888b",
        pattern: "[\\._-]",
        engine: "Python re",
        url: "https://github.com/ElijahTurany/ExpenseTracker/blob/20643b814b5f91fed8b1df678a73a7e66f4c7adb/kivy_venv/Lib/site-packages/numpy/_utils/_pep440.py#L423",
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
    fn setup_rust_181ca8462013dc77(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_181CA8462013DC77,
        GROUP_NAME,
        "count_rust_pattern_181ca8462013dc77"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_181ca8462013dc77)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_181ca8462013dc77)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_181ca8462013dc77)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_181ca8462013dc77)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_181ca8462013dc77)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_181ca8462013dc77)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_181ca8462013dc77)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_181ca8462013dc77)]
    #[bench::space_run(args = (8usize), setup = setup_rust_181ca8462013dc77)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_181ca8462013dc77)]
    #[bench::alternating(args = (10usize), setup = setup_rust_181ca8462013dc77)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_181ca8462013dc77)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_181ca8462013dc77)]
    fn rust_181ca8462013dc77(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_181ca8462013dc77"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_181ca8462013dc77(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_181CA8462013DC77,
        GROUP_NAME,
        "count_rust_pattern_181ca8462013dc77"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_181ca8462013dc77)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_181ca8462013dc77)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_181ca8462013dc77)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_181ca8462013dc77)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_181ca8462013dc77)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_181ca8462013dc77)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_181ca8462013dc77)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_181ca8462013dc77)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_181ca8462013dc77)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_181ca8462013dc77)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_181ca8462013dc77)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_181ca8462013dc77)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_181ca8462013dc77)]
    fn reference_181ca8462013dc77(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_181ca8462013dc77"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_260df3f49630f2ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_260DF3F49630F2EF,
        GROUP_NAME,
        "count_rust_pattern_260df3f49630f2ef"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_260df3f49630f2ef)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_260df3f49630f2ef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_260df3f49630f2ef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_260df3f49630f2ef)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_260df3f49630f2ef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_260df3f49630f2ef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_260df3f49630f2ef)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_260df3f49630f2ef)]
    #[bench::space_run(args = (8usize), setup = setup_rust_260df3f49630f2ef)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_260df3f49630f2ef)]
    #[bench::alternating(args = (10usize), setup = setup_rust_260df3f49630f2ef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_260df3f49630f2ef)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_260df3f49630f2ef)]
    fn rust_260df3f49630f2ef(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_260df3f49630f2ef"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_260df3f49630f2ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_260DF3F49630F2EF,
        GROUP_NAME,
        "count_rust_pattern_260df3f49630f2ef"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_260df3f49630f2ef)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_260df3f49630f2ef)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_260df3f49630f2ef)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_260df3f49630f2ef)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_260df3f49630f2ef)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_260df3f49630f2ef)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_260df3f49630f2ef)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_260df3f49630f2ef)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_260df3f49630f2ef)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_260df3f49630f2ef)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_260df3f49630f2ef)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_260df3f49630f2ef)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_260df3f49630f2ef)]
    fn reference_260df3f49630f2ef(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_260df3f49630f2ef"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_483e2a09ba4df48a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_483E2A09BA4DF48A,
        GROUP_NAME,
        "count_rust_pattern_483e2a09ba4df48a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_483e2a09ba4df48a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_483e2a09ba4df48a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_483e2a09ba4df48a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_483e2a09ba4df48a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_483e2a09ba4df48a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_483e2a09ba4df48a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_483e2a09ba4df48a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_483e2a09ba4df48a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_483e2a09ba4df48a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_483e2a09ba4df48a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_483e2a09ba4df48a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_483e2a09ba4df48a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_483e2a09ba4df48a)]
    fn rust_483e2a09ba4df48a(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_483e2a09ba4df48a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_483e2a09ba4df48a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_483E2A09BA4DF48A,
        GROUP_NAME,
        "count_rust_pattern_483e2a09ba4df48a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_483e2a09ba4df48a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_483e2a09ba4df48a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_483e2a09ba4df48a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_483e2a09ba4df48a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_483e2a09ba4df48a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_483e2a09ba4df48a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_483e2a09ba4df48a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_483e2a09ba4df48a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_483e2a09ba4df48a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_483e2a09ba4df48a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_483e2a09ba4df48a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_483e2a09ba4df48a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_483e2a09ba4df48a)]
    fn reference_483e2a09ba4df48a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_483e2a09ba4df48a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_51d179c9693f5159(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_51D179C9693F5159,
        GROUP_NAME,
        "count_rust_pattern_51d179c9693f5159"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_51d179c9693f5159)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_51d179c9693f5159)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_51d179c9693f5159)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_51d179c9693f5159)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_51d179c9693f5159)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_51d179c9693f5159)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_51d179c9693f5159)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_51d179c9693f5159)]
    #[bench::space_run(args = (8usize), setup = setup_rust_51d179c9693f5159)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_51d179c9693f5159)]
    #[bench::alternating(args = (10usize), setup = setup_rust_51d179c9693f5159)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_51d179c9693f5159)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_51d179c9693f5159)]
    fn rust_51d179c9693f5159(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_51d179c9693f5159"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_51d179c9693f5159(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_51D179C9693F5159,
        GROUP_NAME,
        "count_rust_pattern_51d179c9693f5159"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_51d179c9693f5159)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_51d179c9693f5159)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_51d179c9693f5159)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_51d179c9693f5159)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_51d179c9693f5159)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_51d179c9693f5159)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_51d179c9693f5159)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_51d179c9693f5159)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_51d179c9693f5159)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_51d179c9693f5159)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_51d179c9693f5159)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_51d179c9693f5159)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_51d179c9693f5159)]
    fn reference_51d179c9693f5159(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_51d179c9693f5159"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_84a9b484af5fc4e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_84A9B484AF5FC4E4,
        GROUP_NAME,
        "count_rust_pattern_84a9b484af5fc4e4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_84a9b484af5fc4e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_84a9b484af5fc4e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_84a9b484af5fc4e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_84a9b484af5fc4e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_84a9b484af5fc4e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_84a9b484af5fc4e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_84a9b484af5fc4e4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_84a9b484af5fc4e4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_84a9b484af5fc4e4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_84a9b484af5fc4e4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_84a9b484af5fc4e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_84a9b484af5fc4e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_84a9b484af5fc4e4)]
    fn rust_84a9b484af5fc4e4(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_84a9b484af5fc4e4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_84a9b484af5fc4e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_84A9B484AF5FC4E4,
        GROUP_NAME,
        "count_rust_pattern_84a9b484af5fc4e4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_84a9b484af5fc4e4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_84a9b484af5fc4e4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_84a9b484af5fc4e4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_84a9b484af5fc4e4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_84a9b484af5fc4e4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_84a9b484af5fc4e4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_84a9b484af5fc4e4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_84a9b484af5fc4e4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_84a9b484af5fc4e4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_84a9b484af5fc4e4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_84a9b484af5fc4e4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_84a9b484af5fc4e4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_84a9b484af5fc4e4)]
    fn reference_84a9b484af5fc4e4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_84a9b484af5fc4e4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_94e8000a32b1c232(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_94E8000A32B1C232,
        GROUP_NAME,
        "count_rust_pattern_94e8000a32b1c232"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_94e8000a32b1c232)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_94e8000a32b1c232)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_94e8000a32b1c232)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_94e8000a32b1c232)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_94e8000a32b1c232)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_94e8000a32b1c232)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_94e8000a32b1c232)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_94e8000a32b1c232)]
    #[bench::space_run(args = (8usize), setup = setup_rust_94e8000a32b1c232)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_94e8000a32b1c232)]
    #[bench::alternating(args = (10usize), setup = setup_rust_94e8000a32b1c232)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_94e8000a32b1c232)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_94e8000a32b1c232)]
    fn rust_94e8000a32b1c232(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_94e8000a32b1c232"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_94e8000a32b1c232(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_94E8000A32B1C232,
        GROUP_NAME,
        "count_rust_pattern_94e8000a32b1c232"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_94e8000a32b1c232)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_94e8000a32b1c232)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_94e8000a32b1c232)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_94e8000a32b1c232)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_94e8000a32b1c232)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_94e8000a32b1c232)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_94e8000a32b1c232)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_94e8000a32b1c232)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_94e8000a32b1c232)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_94e8000a32b1c232)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_94e8000a32b1c232)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_94e8000a32b1c232)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_94e8000a32b1c232)]
    fn reference_94e8000a32b1c232(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_94e8000a32b1c232"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc23f03441eae815(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CC23F03441EAE815,
        GROUP_NAME,
        "count_rust_pattern_cc23f03441eae815"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cc23f03441eae815)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc23f03441eae815)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc23f03441eae815)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc23f03441eae815)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc23f03441eae815)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc23f03441eae815)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc23f03441eae815)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc23f03441eae815)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc23f03441eae815)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc23f03441eae815)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc23f03441eae815)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc23f03441eae815)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc23f03441eae815)]
    fn rust_cc23f03441eae815(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc23f03441eae815"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc23f03441eae815(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC23F03441EAE815,
        GROUP_NAME,
        "count_rust_pattern_cc23f03441eae815"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc23f03441eae815)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc23f03441eae815)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc23f03441eae815)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc23f03441eae815)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc23f03441eae815)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc23f03441eae815)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc23f03441eae815)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc23f03441eae815)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc23f03441eae815)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc23f03441eae815)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc23f03441eae815)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc23f03441eae815)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc23f03441eae815)]
    fn reference_cc23f03441eae815(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc23f03441eae815"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d64706e5318ff580(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D64706E5318FF580,
        GROUP_NAME,
        "count_rust_pattern_d64706e5318ff580"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d64706e5318ff580)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d64706e5318ff580)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d64706e5318ff580)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d64706e5318ff580)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d64706e5318ff580)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d64706e5318ff580)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d64706e5318ff580)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d64706e5318ff580)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d64706e5318ff580)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d64706e5318ff580)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d64706e5318ff580)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d64706e5318ff580)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d64706e5318ff580)]
    fn rust_d64706e5318ff580(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d64706e5318ff580"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d64706e5318ff580(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D64706E5318FF580,
        GROUP_NAME,
        "count_rust_pattern_d64706e5318ff580"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d64706e5318ff580)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d64706e5318ff580)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d64706e5318ff580)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d64706e5318ff580)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d64706e5318ff580)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d64706e5318ff580)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d64706e5318ff580)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d64706e5318ff580)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d64706e5318ff580)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d64706e5318ff580)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d64706e5318ff580)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d64706e5318ff580)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d64706e5318ff580)]
    fn reference_d64706e5318ff580(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d64706e5318ff580"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0825e61a750d0c7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0825E61A750D0C7D,
        GROUP_NAME,
        "count_rust_0_9_a_z_0825e61a750d0c7d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0825e61a750d0c7d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0825e61a750d0c7d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0825e61a750d0c7d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0825e61a750d0c7d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0825e61a750d0c7d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0825e61a750d0c7d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0825e61a750d0c7d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0825e61a750d0c7d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0825e61a750d0c7d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0825e61a750d0c7d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0825e61a750d0c7d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0825e61a750d0c7d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0825e61a750d0c7d)]
    fn rust_0825e61a750d0c7d(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0825e61a750d0c7d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0825e61a750d0c7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0825E61A750D0C7D,
        GROUP_NAME,
        "count_rust_0_9_a_z_0825e61a750d0c7d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0825e61a750d0c7d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0825e61a750d0c7d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0825e61a750d0c7d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0825e61a750d0c7d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0825e61a750d0c7d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0825e61a750d0c7d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0825e61a750d0c7d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0825e61a750d0c7d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0825e61a750d0c7d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0825e61a750d0c7d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0825e61a750d0c7d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0825e61a750d0c7d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0825e61a750d0c7d)]
    fn reference_0825e61a750d0c7d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0825e61a750d0c7d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7aae7b57e53ff7fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7AAE7B57E53FF7FD,
        GROUP_NAME,
        "count_rust_a_z_0_9_7aae7b57e53ff7fd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7aae7b57e53ff7fd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7aae7b57e53ff7fd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7aae7b57e53ff7fd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7aae7b57e53ff7fd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7aae7b57e53ff7fd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7aae7b57e53ff7fd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7aae7b57e53ff7fd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7aae7b57e53ff7fd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7aae7b57e53ff7fd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7aae7b57e53ff7fd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7aae7b57e53ff7fd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7aae7b57e53ff7fd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7aae7b57e53ff7fd)]
    fn rust_7aae7b57e53ff7fd(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7aae7b57e53ff7fd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7aae7b57e53ff7fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7AAE7B57E53FF7FD,
        GROUP_NAME,
        "count_rust_a_z_0_9_7aae7b57e53ff7fd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7aae7b57e53ff7fd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7aae7b57e53ff7fd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7aae7b57e53ff7fd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7aae7b57e53ff7fd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7aae7b57e53ff7fd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7aae7b57e53ff7fd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7aae7b57e53ff7fd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7aae7b57e53ff7fd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7aae7b57e53ff7fd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7aae7b57e53ff7fd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7aae7b57e53ff7fd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7aae7b57e53ff7fd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7aae7b57e53ff7fd)]
    fn reference_7aae7b57e53ff7fd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7aae7b57e53ff7fd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_13f83f66c3a03260(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_13F83F66C3A03260,
        GROUP_NAME,
        "count_rust_a_z_a_z_13f83f66c3a03260"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_13f83f66c3a03260)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_13f83f66c3a03260)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_13f83f66c3a03260)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_13f83f66c3a03260)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_13f83f66c3a03260)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_13f83f66c3a03260)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_13f83f66c3a03260)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_13f83f66c3a03260)]
    #[bench::space_run(args = (8usize), setup = setup_rust_13f83f66c3a03260)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_13f83f66c3a03260)]
    #[bench::alternating(args = (10usize), setup = setup_rust_13f83f66c3a03260)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_13f83f66c3a03260)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_13f83f66c3a03260)]
    fn rust_13f83f66c3a03260(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_13f83f66c3a03260"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_13f83f66c3a03260(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_13F83F66C3A03260,
        GROUP_NAME,
        "count_rust_a_z_a_z_13f83f66c3a03260"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_13f83f66c3a03260)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_13f83f66c3a03260)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_13f83f66c3a03260)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_13f83f66c3a03260)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_13f83f66c3a03260)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_13f83f66c3a03260)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_13f83f66c3a03260)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_13f83f66c3a03260)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_13f83f66c3a03260)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_13f83f66c3a03260)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_13f83f66c3a03260)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_13f83f66c3a03260)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_13f83f66c3a03260)]
    fn reference_13f83f66c3a03260(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_13f83f66c3a03260"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5be3f6aeb154a492(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5BE3F6AEB154A492,
        GROUP_NAME,
        "count_rust_ss_parse_5be3f6aeb154a492"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5be3f6aeb154a492)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5be3f6aeb154a492)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5be3f6aeb154a492)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5be3f6aeb154a492)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5be3f6aeb154a492)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5be3f6aeb154a492)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5be3f6aeb154a492)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5be3f6aeb154a492)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5be3f6aeb154a492)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5be3f6aeb154a492)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5be3f6aeb154a492)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5be3f6aeb154a492)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5be3f6aeb154a492)]
    fn rust_5be3f6aeb154a492(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5be3f6aeb154a492"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5be3f6aeb154a492(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5BE3F6AEB154A492,
        GROUP_NAME,
        "count_rust_ss_parse_5be3f6aeb154a492"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5be3f6aeb154a492)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5be3f6aeb154a492)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5be3f6aeb154a492)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5be3f6aeb154a492)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5be3f6aeb154a492)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5be3f6aeb154a492)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5be3f6aeb154a492)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5be3f6aeb154a492)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5be3f6aeb154a492)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5be3f6aeb154a492)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5be3f6aeb154a492)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5be3f6aeb154a492)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5be3f6aeb154a492)]
    fn reference_5be3f6aeb154a492(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5be3f6aeb154a492"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_368cc7cd35af8963(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_368CC7CD35AF8963,
        GROUP_NAME,
        "count_rust_domain_368cc7cd35af8963"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_368cc7cd35af8963)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_368cc7cd35af8963)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_368cc7cd35af8963)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_368cc7cd35af8963)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_368cc7cd35af8963)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_368cc7cd35af8963)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_368cc7cd35af8963)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_368cc7cd35af8963)]
    #[bench::space_run(args = (8usize), setup = setup_rust_368cc7cd35af8963)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_368cc7cd35af8963)]
    #[bench::alternating(args = (10usize), setup = setup_rust_368cc7cd35af8963)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_368cc7cd35af8963)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_368cc7cd35af8963)]
    fn rust_368cc7cd35af8963(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_368cc7cd35af8963"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_368cc7cd35af8963(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_368CC7CD35AF8963,
        GROUP_NAME,
        "count_rust_domain_368cc7cd35af8963"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_368cc7cd35af8963)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_368cc7cd35af8963)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_368cc7cd35af8963)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_368cc7cd35af8963)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_368cc7cd35af8963)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_368cc7cd35af8963)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_368cc7cd35af8963)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_368cc7cd35af8963)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_368cc7cd35af8963)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_368cc7cd35af8963)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_368cc7cd35af8963)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_368cc7cd35af8963)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_368cc7cd35af8963)]
    fn reference_368cc7cd35af8963(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_368cc7cd35af8963"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0de2f10d96666de3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0DE2F10D96666DE3,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_0de2f10d96666de3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0de2f10d96666de3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0de2f10d96666de3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0de2f10d96666de3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0de2f10d96666de3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0de2f10d96666de3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0de2f10d96666de3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0de2f10d96666de3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0de2f10d96666de3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0de2f10d96666de3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0de2f10d96666de3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0de2f10d96666de3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0de2f10d96666de3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0de2f10d96666de3)]
    fn rust_0de2f10d96666de3(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0de2f10d96666de3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0de2f10d96666de3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0DE2F10D96666DE3,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_0de2f10d96666de3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0de2f10d96666de3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0de2f10d96666de3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0de2f10d96666de3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0de2f10d96666de3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0de2f10d96666de3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0de2f10d96666de3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0de2f10d96666de3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0de2f10d96666de3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0de2f10d96666de3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0de2f10d96666de3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0de2f10d96666de3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0de2f10d96666de3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0de2f10d96666de3)]
    fn reference_0de2f10d96666de3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0de2f10d96666de3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_063d05036b4e4b05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_063D05036B4E4B05,
        GROUP_NAME,
        "count_rust_pattern_063d05036b4e4b05"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_063d05036b4e4b05)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_063d05036b4e4b05)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_063d05036b4e4b05)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_063d05036b4e4b05)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_063d05036b4e4b05)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_063d05036b4e4b05)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_063d05036b4e4b05)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_063d05036b4e4b05)]
    #[bench::space_run(args = (8usize), setup = setup_rust_063d05036b4e4b05)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_063d05036b4e4b05)]
    #[bench::alternating(args = (10usize), setup = setup_rust_063d05036b4e4b05)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_063d05036b4e4b05)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_063d05036b4e4b05)]
    fn rust_063d05036b4e4b05(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_063d05036b4e4b05"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_063d05036b4e4b05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_063D05036B4E4B05,
        GROUP_NAME,
        "count_rust_pattern_063d05036b4e4b05"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_063d05036b4e4b05)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_063d05036b4e4b05)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_063d05036b4e4b05)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_063d05036b4e4b05)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_063d05036b4e4b05)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_063d05036b4e4b05)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_063d05036b4e4b05)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_063d05036b4e4b05)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_063d05036b4e4b05)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_063d05036b4e4b05)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_063d05036b4e4b05)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_063d05036b4e4b05)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_063d05036b4e4b05)]
    fn reference_063d05036b4e4b05(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_063d05036b4e4b05"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1981a80926a75776(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1981A80926A75776, GROUP_NAME, "count_rust_i_x_1981a80926a75776")]
    #[bench::empty(args = (0usize), setup = setup_rust_1981a80926a75776)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1981a80926a75776)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1981a80926a75776)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1981a80926a75776)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1981a80926a75776)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1981a80926a75776)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1981a80926a75776)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1981a80926a75776)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1981a80926a75776)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1981a80926a75776)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1981a80926a75776)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1981a80926a75776)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1981a80926a75776)]
    fn rust_1981a80926a75776(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1981a80926a75776"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1981a80926a75776(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1981A80926A75776,
        GROUP_NAME,
        "count_rust_i_x_1981a80926a75776"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1981a80926a75776)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1981a80926a75776)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1981a80926a75776)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1981a80926a75776)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1981a80926a75776)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1981a80926a75776)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1981a80926a75776)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1981a80926a75776)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1981a80926a75776)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1981a80926a75776)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1981a80926a75776)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1981a80926a75776)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1981a80926a75776)]
    fn reference_1981a80926a75776(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1981a80926a75776"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b11c4c2e3e4c6fd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B11C4C2E3E4C6FD5, GROUP_NAME, "count_rust_td_dm_b11c4c2e3e4c6fd5")]
    #[bench::empty(args = (0usize), setup = setup_rust_b11c4c2e3e4c6fd5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b11c4c2e3e4c6fd5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b11c4c2e3e4c6fd5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b11c4c2e3e4c6fd5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b11c4c2e3e4c6fd5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b11c4c2e3e4c6fd5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b11c4c2e3e4c6fd5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b11c4c2e3e4c6fd5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b11c4c2e3e4c6fd5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b11c4c2e3e4c6fd5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b11c4c2e3e4c6fd5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b11c4c2e3e4c6fd5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b11c4c2e3e4c6fd5)]
    fn rust_b11c4c2e3e4c6fd5(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b11c4c2e3e4c6fd5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b11c4c2e3e4c6fd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B11C4C2E3E4C6FD5,
        GROUP_NAME,
        "count_rust_td_dm_b11c4c2e3e4c6fd5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b11c4c2e3e4c6fd5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b11c4c2e3e4c6fd5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b11c4c2e3e4c6fd5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b11c4c2e3e4c6fd5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b11c4c2e3e4c6fd5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b11c4c2e3e4c6fd5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b11c4c2e3e4c6fd5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b11c4c2e3e4c6fd5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b11c4c2e3e4c6fd5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b11c4c2e3e4c6fd5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b11c4c2e3e4c6fd5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b11c4c2e3e4c6fd5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b11c4c2e3e4c6fd5)]
    fn reference_b11c4c2e3e4c6fd5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b11c4c2e3e4c6fd5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_37dc61a36d0446fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_37DC61A36D0446FA,
        GROUP_NAME,
        "count_rust_phase_boundary_v3_9_37dc61a36d0446fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_37dc61a36d0446fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_37dc61a36d0446fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_37dc61a36d0446fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_37dc61a36d0446fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_37dc61a36d0446fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_37dc61a36d0446fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_37dc61a36d0446fa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_37dc61a36d0446fa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_37dc61a36d0446fa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_37dc61a36d0446fa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_37dc61a36d0446fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_37dc61a36d0446fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_37dc61a36d0446fa)]
    fn rust_37dc61a36d0446fa(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_37dc61a36d0446fa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_37dc61a36d0446fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_37DC61A36D0446FA,
        GROUP_NAME,
        "count_rust_phase_boundary_v3_9_37dc61a36d0446fa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_37dc61a36d0446fa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_37dc61a36d0446fa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_37dc61a36d0446fa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_37dc61a36d0446fa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_37dc61a36d0446fa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_37dc61a36d0446fa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_37dc61a36d0446fa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_37dc61a36d0446fa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_37dc61a36d0446fa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_37dc61a36d0446fa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_37dc61a36d0446fa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_37dc61a36d0446fa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_37dc61a36d0446fa)]
    fn reference_37dc61a36d0446fa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_37dc61a36d0446fa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_85d986fc2cff64e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_85D986FC2CFF64E7,
        GROUP_NAME,
        "count_rust_a_za_z_85d986fc2cff64e7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_85d986fc2cff64e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_85d986fc2cff64e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_85d986fc2cff64e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_85d986fc2cff64e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_85d986fc2cff64e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_85d986fc2cff64e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_85d986fc2cff64e7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_85d986fc2cff64e7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_85d986fc2cff64e7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_85d986fc2cff64e7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_85d986fc2cff64e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_85d986fc2cff64e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_85d986fc2cff64e7)]
    fn rust_85d986fc2cff64e7(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_85d986fc2cff64e7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_85d986fc2cff64e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_85D986FC2CFF64E7,
        GROUP_NAME,
        "count_rust_a_za_z_85d986fc2cff64e7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_85d986fc2cff64e7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_85d986fc2cff64e7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_85d986fc2cff64e7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_85d986fc2cff64e7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_85d986fc2cff64e7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_85d986fc2cff64e7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_85d986fc2cff64e7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_85d986fc2cff64e7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_85d986fc2cff64e7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_85d986fc2cff64e7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_85d986fc2cff64e7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_85d986fc2cff64e7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_85d986fc2cff64e7)]
    fn reference_85d986fc2cff64e7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_85d986fc2cff64e7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_abc0cd6243a44b46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ABC0CD6243A44B46,
        GROUP_NAME,
        "count_rust_a_za_z_abc0cd6243a44b46"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_abc0cd6243a44b46)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_abc0cd6243a44b46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_abc0cd6243a44b46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_abc0cd6243a44b46)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_abc0cd6243a44b46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_abc0cd6243a44b46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_abc0cd6243a44b46)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_abc0cd6243a44b46)]
    #[bench::space_run(args = (8usize), setup = setup_rust_abc0cd6243a44b46)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_abc0cd6243a44b46)]
    #[bench::alternating(args = (10usize), setup = setup_rust_abc0cd6243a44b46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_abc0cd6243a44b46)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_abc0cd6243a44b46)]
    fn rust_abc0cd6243a44b46(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_abc0cd6243a44b46"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_abc0cd6243a44b46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ABC0CD6243A44B46,
        GROUP_NAME,
        "count_rust_a_za_z_abc0cd6243a44b46"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_abc0cd6243a44b46)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_abc0cd6243a44b46)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_abc0cd6243a44b46)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_abc0cd6243a44b46)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_abc0cd6243a44b46)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_abc0cd6243a44b46)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_abc0cd6243a44b46)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_abc0cd6243a44b46)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_abc0cd6243a44b46)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_abc0cd6243a44b46)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_abc0cd6243a44b46)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_abc0cd6243a44b46)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_abc0cd6243a44b46)]
    fn reference_abc0cd6243a44b46(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_abc0cd6243a44b46"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dacf4cf4f921b33c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DACF4CF4F921B33C,
        GROUP_NAME,
        "count_rust_a_za_z_dacf4cf4f921b33c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dacf4cf4f921b33c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dacf4cf4f921b33c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dacf4cf4f921b33c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dacf4cf4f921b33c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dacf4cf4f921b33c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dacf4cf4f921b33c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dacf4cf4f921b33c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dacf4cf4f921b33c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dacf4cf4f921b33c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dacf4cf4f921b33c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dacf4cf4f921b33c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dacf4cf4f921b33c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dacf4cf4f921b33c)]
    fn rust_dacf4cf4f921b33c(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dacf4cf4f921b33c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dacf4cf4f921b33c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DACF4CF4F921B33C,
        GROUP_NAME,
        "count_rust_a_za_z_dacf4cf4f921b33c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dacf4cf4f921b33c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dacf4cf4f921b33c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dacf4cf4f921b33c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dacf4cf4f921b33c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dacf4cf4f921b33c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dacf4cf4f921b33c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dacf4cf4f921b33c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dacf4cf4f921b33c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dacf4cf4f921b33c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dacf4cf4f921b33c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dacf4cf4f921b33c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dacf4cf4f921b33c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dacf4cf4f921b33c)]
    fn reference_dacf4cf4f921b33c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dacf4cf4f921b33c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3dc8a5e909fa32ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3DC8A5E909FA32EA,
        GROUP_NAME,
        "count_rust_enforcement_v3_9_2_3dc8a5e909fa32ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3dc8a5e909fa32ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3dc8a5e909fa32ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3dc8a5e909fa32ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3dc8a5e909fa32ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3dc8a5e909fa32ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3dc8a5e909fa32ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3dc8a5e909fa32ea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3dc8a5e909fa32ea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3dc8a5e909fa32ea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3dc8a5e909fa32ea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3dc8a5e909fa32ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3dc8a5e909fa32ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3dc8a5e909fa32ea)]
    fn rust_3dc8a5e909fa32ea(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3dc8a5e909fa32ea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3dc8a5e909fa32ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3DC8A5E909FA32EA,
        GROUP_NAME,
        "count_rust_enforcement_v3_9_2_3dc8a5e909fa32ea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3dc8a5e909fa32ea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3dc8a5e909fa32ea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3dc8a5e909fa32ea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3dc8a5e909fa32ea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3dc8a5e909fa32ea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3dc8a5e909fa32ea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3dc8a5e909fa32ea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3dc8a5e909fa32ea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3dc8a5e909fa32ea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3dc8a5e909fa32ea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3dc8a5e909fa32ea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3dc8a5e909fa32ea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3dc8a5e909fa32ea)]
    fn reference_3dc8a5e909fa32ea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3dc8a5e909fa32ea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f4b6e1d094e9c040(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F4B6E1D094E9C040,
        GROUP_NAME,
        "count_rust_p_header_very_permissive_f4b6e1d094e9c040"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f4b6e1d094e9c040)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f4b6e1d094e9c040)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f4b6e1d094e9c040)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f4b6e1d094e9c040)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f4b6e1d094e9c040)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f4b6e1d094e9c040)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f4b6e1d094e9c040)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f4b6e1d094e9c040)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f4b6e1d094e9c040)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f4b6e1d094e9c040)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f4b6e1d094e9c040)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f4b6e1d094e9c040)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f4b6e1d094e9c040)]
    fn rust_f4b6e1d094e9c040(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f4b6e1d094e9c040"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f4b6e1d094e9c040(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F4B6E1D094E9C040,
        GROUP_NAME,
        "count_rust_p_header_very_permissive_f4b6e1d094e9c040"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f4b6e1d094e9c040)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f4b6e1d094e9c040)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f4b6e1d094e9c040)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f4b6e1d094e9c040)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f4b6e1d094e9c040)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f4b6e1d094e9c040)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f4b6e1d094e9c040)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f4b6e1d094e9c040)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f4b6e1d094e9c040)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f4b6e1d094e9c040)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f4b6e1d094e9c040)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f4b6e1d094e9c040)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f4b6e1d094e9c040)]
    fn reference_f4b6e1d094e9c040(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f4b6e1d094e9c040"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0a027a7ebf7d570a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0A027A7EBF7D570A,
        GROUP_NAME,
        "count_rust_x00_x08_x0a_x1f_0a027a7ebf7d570a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0a027a7ebf7d570a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0a027a7ebf7d570a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0a027a7ebf7d570a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0a027a7ebf7d570a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0a027a7ebf7d570a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0a027a7ebf7d570a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0a027a7ebf7d570a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0a027a7ebf7d570a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0a027a7ebf7d570a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0a027a7ebf7d570a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0a027a7ebf7d570a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0a027a7ebf7d570a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0a027a7ebf7d570a)]
    fn rust_0a027a7ebf7d570a(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0a027a7ebf7d570a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0a027a7ebf7d570a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0A027A7EBF7D570A,
        GROUP_NAME,
        "count_rust_x00_x08_x0a_x1f_0a027a7ebf7d570a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0a027a7ebf7d570a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0a027a7ebf7d570a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0a027a7ebf7d570a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0a027a7ebf7d570a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0a027a7ebf7d570a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0a027a7ebf7d570a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0a027a7ebf7d570a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0a027a7ebf7d570a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0a027a7ebf7d570a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0a027a7ebf7d570a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0a027a7ebf7d570a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0a027a7ebf7d570a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0a027a7ebf7d570a)]
    fn reference_0a027a7ebf7d570a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0a027a7ebf7d570a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_19bbf96f084fa2c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_19BBF96F084FA2C5,
        GROUP_NAME,
        "count_rust_x00_x01_x02_x03_19bbf96f084fa2c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_19bbf96f084fa2c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_19bbf96f084fa2c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_19bbf96f084fa2c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_19bbf96f084fa2c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_19bbf96f084fa2c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_19bbf96f084fa2c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_19bbf96f084fa2c5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_19bbf96f084fa2c5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_19bbf96f084fa2c5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_19bbf96f084fa2c5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_19bbf96f084fa2c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_19bbf96f084fa2c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_19bbf96f084fa2c5)]
    fn rust_19bbf96f084fa2c5(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_19bbf96f084fa2c5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_19bbf96f084fa2c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_19BBF96F084FA2C5,
        GROUP_NAME,
        "count_rust_x00_x01_x02_x03_19bbf96f084fa2c5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_19bbf96f084fa2c5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_19bbf96f084fa2c5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_19bbf96f084fa2c5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_19bbf96f084fa2c5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_19bbf96f084fa2c5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_19bbf96f084fa2c5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_19bbf96f084fa2c5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_19bbf96f084fa2c5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_19bbf96f084fa2c5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_19bbf96f084fa2c5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_19bbf96f084fa2c5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_19bbf96f084fa2c5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_19bbf96f084fa2c5)]
    fn reference_19bbf96f084fa2c5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_19bbf96f084fa2c5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1c306e4dc11827a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1C306E4DC11827A4,
        GROUP_NAME,
        "count_rust_pattern_1c306e4dc11827a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1c306e4dc11827a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1c306e4dc11827a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1c306e4dc11827a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1c306e4dc11827a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1c306e4dc11827a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1c306e4dc11827a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1c306e4dc11827a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1c306e4dc11827a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1c306e4dc11827a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1c306e4dc11827a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1c306e4dc11827a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1c306e4dc11827a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1c306e4dc11827a4)]
    fn rust_1c306e4dc11827a4(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1c306e4dc11827a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1c306e4dc11827a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1C306E4DC11827A4,
        GROUP_NAME,
        "count_rust_pattern_1c306e4dc11827a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1c306e4dc11827a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1c306e4dc11827a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1c306e4dc11827a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1c306e4dc11827a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1c306e4dc11827a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1c306e4dc11827a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1c306e4dc11827a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1c306e4dc11827a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1c306e4dc11827a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1c306e4dc11827a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1c306e4dc11827a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1c306e4dc11827a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1c306e4dc11827a4)]
    fn reference_1c306e4dc11827a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1c306e4dc11827a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2b50bb17986bd68a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2B50BB17986BD68A,
        GROUP_NAME,
        "count_rust_x00_x1f_x7f_2b50bb17986bd68a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2b50bb17986bd68a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2b50bb17986bd68a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2b50bb17986bd68a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2b50bb17986bd68a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2b50bb17986bd68a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2b50bb17986bd68a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2b50bb17986bd68a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2b50bb17986bd68a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2b50bb17986bd68a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2b50bb17986bd68a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2b50bb17986bd68a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2b50bb17986bd68a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2b50bb17986bd68a)]
    fn rust_2b50bb17986bd68a(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2b50bb17986bd68a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2b50bb17986bd68a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2B50BB17986BD68A,
        GROUP_NAME,
        "count_rust_x00_x1f_x7f_2b50bb17986bd68a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2b50bb17986bd68a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2b50bb17986bd68a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2b50bb17986bd68a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2b50bb17986bd68a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2b50bb17986bd68a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2b50bb17986bd68a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2b50bb17986bd68a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2b50bb17986bd68a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2b50bb17986bd68a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2b50bb17986bd68a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2b50bb17986bd68a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2b50bb17986bd68a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2b50bb17986bd68a)]
    fn reference_2b50bb17986bd68a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2b50bb17986bd68a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3185b9d3d9de62bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3185B9D3D9DE62BC,
        GROUP_NAME,
        "count_rust_pattern_3185b9d3d9de62bc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3185b9d3d9de62bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3185b9d3d9de62bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3185b9d3d9de62bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3185b9d3d9de62bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3185b9d3d9de62bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3185b9d3d9de62bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3185b9d3d9de62bc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3185b9d3d9de62bc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3185b9d3d9de62bc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3185b9d3d9de62bc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3185b9d3d9de62bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3185b9d3d9de62bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3185b9d3d9de62bc)]
    fn rust_3185b9d3d9de62bc(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3185b9d3d9de62bc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3185b9d3d9de62bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3185B9D3D9DE62BC,
        GROUP_NAME,
        "count_rust_pattern_3185b9d3d9de62bc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3185b9d3d9de62bc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3185b9d3d9de62bc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3185b9d3d9de62bc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3185b9d3d9de62bc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3185b9d3d9de62bc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3185b9d3d9de62bc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3185b9d3d9de62bc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3185b9d3d9de62bc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3185b9d3d9de62bc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3185b9d3d9de62bc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3185b9d3d9de62bc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3185b9d3d9de62bc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3185b9d3d9de62bc)]
    fn reference_3185b9d3d9de62bc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3185b9d3d9de62bc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_34e4e26460aee1f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_34E4E26460AEE1F6, GROUP_NAME, "count_rust_r_n_t_34e4e26460aee1f6")]
    #[bench::empty(args = (0usize), setup = setup_rust_34e4e26460aee1f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_34e4e26460aee1f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_34e4e26460aee1f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_34e4e26460aee1f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_34e4e26460aee1f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_34e4e26460aee1f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_34e4e26460aee1f6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_34e4e26460aee1f6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_34e4e26460aee1f6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_34e4e26460aee1f6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_34e4e26460aee1f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_34e4e26460aee1f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_34e4e26460aee1f6)]
    fn rust_34e4e26460aee1f6(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_34e4e26460aee1f6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_34e4e26460aee1f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_34E4E26460AEE1F6,
        GROUP_NAME,
        "count_rust_r_n_t_34e4e26460aee1f6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_34e4e26460aee1f6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_34e4e26460aee1f6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_34e4e26460aee1f6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_34e4e26460aee1f6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_34e4e26460aee1f6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_34e4e26460aee1f6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_34e4e26460aee1f6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_34e4e26460aee1f6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_34e4e26460aee1f6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_34e4e26460aee1f6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_34e4e26460aee1f6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_34e4e26460aee1f6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_34e4e26460aee1f6)]
    fn reference_34e4e26460aee1f6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_34e4e26460aee1f6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_60e235f5b81d621c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_60E235F5B81D621C,
        GROUP_NAME,
        "count_rust_t_n_r_f_60e235f5b81d621c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_60e235f5b81d621c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_60e235f5b81d621c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_60e235f5b81d621c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_60e235f5b81d621c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_60e235f5b81d621c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_60e235f5b81d621c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_60e235f5b81d621c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_60e235f5b81d621c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_60e235f5b81d621c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_60e235f5b81d621c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_60e235f5b81d621c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_60e235f5b81d621c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_60e235f5b81d621c)]
    fn rust_60e235f5b81d621c(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_60e235f5b81d621c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_60e235f5b81d621c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_60E235F5B81D621C,
        GROUP_NAME,
        "count_rust_t_n_r_f_60e235f5b81d621c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_60e235f5b81d621c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_60e235f5b81d621c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_60e235f5b81d621c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_60e235f5b81d621c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_60e235f5b81d621c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_60e235f5b81d621c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_60e235f5b81d621c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_60e235f5b81d621c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_60e235f5b81d621c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_60e235f5b81d621c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_60e235f5b81d621c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_60e235f5b81d621c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_60e235f5b81d621c)]
    fn reference_60e235f5b81d621c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_60e235f5b81d621c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_70af2f75b45ef25e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_70AF2F75B45EF25E,
        GROUP_NAME,
        "count_rust_pattern_70af2f75b45ef25e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_70af2f75b45ef25e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_70af2f75b45ef25e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_70af2f75b45ef25e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_70af2f75b45ef25e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_70af2f75b45ef25e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_70af2f75b45ef25e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_70af2f75b45ef25e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_70af2f75b45ef25e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_70af2f75b45ef25e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_70af2f75b45ef25e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_70af2f75b45ef25e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_70af2f75b45ef25e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_70af2f75b45ef25e)]
    fn rust_70af2f75b45ef25e(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_70af2f75b45ef25e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_70af2f75b45ef25e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_70AF2F75B45EF25E,
        GROUP_NAME,
        "count_rust_pattern_70af2f75b45ef25e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_70af2f75b45ef25e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_70af2f75b45ef25e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_70af2f75b45ef25e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_70af2f75b45ef25e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_70af2f75b45ef25e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_70af2f75b45ef25e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_70af2f75b45ef25e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_70af2f75b45ef25e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_70af2f75b45ef25e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_70af2f75b45ef25e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_70af2f75b45ef25e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_70af2f75b45ef25e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_70af2f75b45ef25e)]
    fn reference_70af2f75b45ef25e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_70af2f75b45ef25e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7e16d9439d4f888b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7E16D9439D4F888B,
        GROUP_NAME,
        "count_rust_pattern_7e16d9439d4f888b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7e16d9439d4f888b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7e16d9439d4f888b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7e16d9439d4f888b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7e16d9439d4f888b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7e16d9439d4f888b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7e16d9439d4f888b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7e16d9439d4f888b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7e16d9439d4f888b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7e16d9439d4f888b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7e16d9439d4f888b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7e16d9439d4f888b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7e16d9439d4f888b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7e16d9439d4f888b)]
    fn rust_7e16d9439d4f888b(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7e16d9439d4f888b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7e16d9439d4f888b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7E16D9439D4F888B,
        GROUP_NAME,
        "count_rust_pattern_7e16d9439d4f888b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7e16d9439d4f888b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7e16d9439d4f888b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7e16d9439d4f888b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7e16d9439d4f888b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7e16d9439d4f888b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7e16d9439d4f888b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7e16d9439d4f888b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7e16d9439d4f888b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7e16d9439d4f888b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7e16d9439d4f888b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7e16d9439d4f888b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7e16d9439d4f888b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7e16d9439d4f888b)]
    fn reference_7e16d9439d4f888b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7e16d9439d4f888b"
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
                criterion::BenchmarkId::new(RUST_181CA8462013DC77.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_181ca8462013dc77(regime);
                    bencher.iter(|| rust_181ca8462013dc77(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_181CA8462013DC77.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_181ca8462013dc77(regime);
                    bencher.iter(|| reference_181ca8462013dc77(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_260DF3F49630F2EF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_260df3f49630f2ef(regime);
                    bencher.iter(|| rust_260df3f49630f2ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_260DF3F49630F2EF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_260df3f49630f2ef(regime);
                    bencher.iter(|| reference_260df3f49630f2ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_483E2A09BA4DF48A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_483e2a09ba4df48a(regime);
                    bencher.iter(|| rust_483e2a09ba4df48a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_483E2A09BA4DF48A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_483e2a09ba4df48a(regime);
                    bencher.iter(|| reference_483e2a09ba4df48a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_51D179C9693F5159.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_51d179c9693f5159(regime);
                    bencher.iter(|| rust_51d179c9693f5159(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_51D179C9693F5159.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_51d179c9693f5159(regime);
                    bencher.iter(|| reference_51d179c9693f5159(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_84A9B484AF5FC4E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_84a9b484af5fc4e4(regime);
                    bencher.iter(|| rust_84a9b484af5fc4e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_84A9B484AF5FC4E4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_84a9b484af5fc4e4(regime);
                    bencher.iter(|| reference_84a9b484af5fc4e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_94E8000A32B1C232.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_94e8000a32b1c232(regime);
                    bencher.iter(|| rust_94e8000a32b1c232(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_94E8000A32B1C232.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_94e8000a32b1c232(regime);
                    bencher.iter(|| reference_94e8000a32b1c232(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC23F03441EAE815.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc23f03441eae815(regime);
                    bencher.iter(|| rust_cc23f03441eae815(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC23F03441EAE815.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc23f03441eae815(regime);
                    bencher.iter(|| reference_cc23f03441eae815(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D64706E5318FF580.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d64706e5318ff580(regime);
                    bencher.iter(|| rust_d64706e5318ff580(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D64706E5318FF580.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d64706e5318ff580(regime);
                    bencher.iter(|| reference_d64706e5318ff580(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0825E61A750D0C7D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0825e61a750d0c7d(regime);
                    bencher.iter(|| rust_0825e61a750d0c7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0825E61A750D0C7D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0825e61a750d0c7d(regime);
                    bencher.iter(|| reference_0825e61a750d0c7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7AAE7B57E53FF7FD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7aae7b57e53ff7fd(regime);
                    bencher.iter(|| rust_7aae7b57e53ff7fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7AAE7B57E53FF7FD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7aae7b57e53ff7fd(regime);
                    bencher.iter(|| reference_7aae7b57e53ff7fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_13F83F66C3A03260.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_13f83f66c3a03260(regime);
                    bencher.iter(|| rust_13f83f66c3a03260(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_13F83F66C3A03260.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_13f83f66c3a03260(regime);
                    bencher.iter(|| reference_13f83f66c3a03260(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5BE3F6AEB154A492.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5be3f6aeb154a492(regime);
                    bencher.iter(|| rust_5be3f6aeb154a492(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5BE3F6AEB154A492.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5be3f6aeb154a492(regime);
                    bencher.iter(|| reference_5be3f6aeb154a492(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_368CC7CD35AF8963.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_368cc7cd35af8963(regime);
                    bencher.iter(|| rust_368cc7cd35af8963(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_368CC7CD35AF8963.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_368cc7cd35af8963(regime);
                    bencher.iter(|| reference_368cc7cd35af8963(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0DE2F10D96666DE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0de2f10d96666de3(regime);
                    bencher.iter(|| rust_0de2f10d96666de3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0DE2F10D96666DE3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0de2f10d96666de3(regime);
                    bencher.iter(|| reference_0de2f10d96666de3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_063D05036B4E4B05.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_063d05036b4e4b05(regime);
                    bencher.iter(|| rust_063d05036b4e4b05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_063D05036B4E4B05.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_063d05036b4e4b05(regime);
                    bencher.iter(|| reference_063d05036b4e4b05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1981A80926A75776.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1981a80926a75776(regime);
                    bencher.iter(|| rust_1981a80926a75776(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1981A80926A75776.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1981a80926a75776(regime);
                    bencher.iter(|| reference_1981a80926a75776(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B11C4C2E3E4C6FD5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b11c4c2e3e4c6fd5(regime);
                    bencher.iter(|| rust_b11c4c2e3e4c6fd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B11C4C2E3E4C6FD5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b11c4c2e3e4c6fd5(regime);
                    bencher.iter(|| reference_b11c4c2e3e4c6fd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_37DC61A36D0446FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_37dc61a36d0446fa(regime);
                    bencher.iter(|| rust_37dc61a36d0446fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_37DC61A36D0446FA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_37dc61a36d0446fa(regime);
                    bencher.iter(|| reference_37dc61a36d0446fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_85D986FC2CFF64E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_85d986fc2cff64e7(regime);
                    bencher.iter(|| rust_85d986fc2cff64e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_85D986FC2CFF64E7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_85d986fc2cff64e7(regime);
                    bencher.iter(|| reference_85d986fc2cff64e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ABC0CD6243A44B46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_abc0cd6243a44b46(regime);
                    bencher.iter(|| rust_abc0cd6243a44b46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ABC0CD6243A44B46.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_abc0cd6243a44b46(regime);
                    bencher.iter(|| reference_abc0cd6243a44b46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DACF4CF4F921B33C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dacf4cf4f921b33c(regime);
                    bencher.iter(|| rust_dacf4cf4f921b33c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DACF4CF4F921B33C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dacf4cf4f921b33c(regime);
                    bencher.iter(|| reference_dacf4cf4f921b33c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3DC8A5E909FA32EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3dc8a5e909fa32ea(regime);
                    bencher.iter(|| rust_3dc8a5e909fa32ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3DC8A5E909FA32EA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3dc8a5e909fa32ea(regime);
                    bencher.iter(|| reference_3dc8a5e909fa32ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F4B6E1D094E9C040.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f4b6e1d094e9c040(regime);
                    bencher.iter(|| rust_f4b6e1d094e9c040(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F4B6E1D094E9C040.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f4b6e1d094e9c040(regime);
                    bencher.iter(|| reference_f4b6e1d094e9c040(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0A027A7EBF7D570A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0a027a7ebf7d570a(regime);
                    bencher.iter(|| rust_0a027a7ebf7d570a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0A027A7EBF7D570A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0a027a7ebf7d570a(regime);
                    bencher.iter(|| reference_0a027a7ebf7d570a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_19BBF96F084FA2C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_19bbf96f084fa2c5(regime);
                    bencher.iter(|| rust_19bbf96f084fa2c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_19BBF96F084FA2C5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_19bbf96f084fa2c5(regime);
                    bencher.iter(|| reference_19bbf96f084fa2c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1C306E4DC11827A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1c306e4dc11827a4(regime);
                    bencher.iter(|| rust_1c306e4dc11827a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1C306E4DC11827A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1c306e4dc11827a4(regime);
                    bencher.iter(|| reference_1c306e4dc11827a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2B50BB17986BD68A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2b50bb17986bd68a(regime);
                    bencher.iter(|| rust_2b50bb17986bd68a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2B50BB17986BD68A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2b50bb17986bd68a(regime);
                    bencher.iter(|| reference_2b50bb17986bd68a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3185B9D3D9DE62BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3185b9d3d9de62bc(regime);
                    bencher.iter(|| rust_3185b9d3d9de62bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3185B9D3D9DE62BC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3185b9d3d9de62bc(regime);
                    bencher.iter(|| reference_3185b9d3d9de62bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_34E4E26460AEE1F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_34e4e26460aee1f6(regime);
                    bencher.iter(|| rust_34e4e26460aee1f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_34E4E26460AEE1F6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_34e4e26460aee1f6(regime);
                    bencher.iter(|| reference_34e4e26460aee1f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_60E235F5B81D621C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_60e235f5b81d621c(regime);
                    bencher.iter(|| rust_60e235f5b81d621c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_60E235F5B81D621C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_60e235f5b81d621c(regime);
                    bencher.iter(|| reference_60e235f5b81d621c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_70AF2F75B45EF25E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_70af2f75b45ef25e(regime);
                    bencher.iter(|| rust_70af2f75b45ef25e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_70AF2F75B45EF25E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_70af2f75b45ef25e(regime);
                    bencher.iter(|| reference_70af2f75b45ef25e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7E16D9439D4F888B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7e16d9439d4f888b(regime);
                    bencher.iter(|| rust_7e16d9439d4f888b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7E16D9439D4F888B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7e16d9439d4f888b(regime);
                    bencher.iter(|| reference_7e16d9439d4f888b(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_181CA8462013DC77 , REFERENCE_181CA8462013DC77 , RUST_260DF3F49630F2EF , REFERENCE_260DF3F49630F2EF , RUST_483E2A09BA4DF48A , REFERENCE_483E2A09BA4DF48A , RUST_51D179C9693F5159 , REFERENCE_51D179C9693F5159 , RUST_84A9B484AF5FC4E4 , REFERENCE_84A9B484AF5FC4E4 , RUST_94E8000A32B1C232 , REFERENCE_94E8000A32B1C232 , RUST_CC23F03441EAE815 , REFERENCE_CC23F03441EAE815 , RUST_D64706E5318FF580 , REFERENCE_D64706E5318FF580 , RUST_0825E61A750D0C7D , REFERENCE_0825E61A750D0C7D , RUST_7AAE7B57E53FF7FD , REFERENCE_7AAE7B57E53FF7FD , RUST_13F83F66C3A03260 , REFERENCE_13F83F66C3A03260 , RUST_5BE3F6AEB154A492 , REFERENCE_5BE3F6AEB154A492 , RUST_368CC7CD35AF8963 , REFERENCE_368CC7CD35AF8963 , RUST_0DE2F10D96666DE3 , REFERENCE_0DE2F10D96666DE3 , RUST_063D05036B4E4B05 , REFERENCE_063D05036B4E4B05 , RUST_1981A80926A75776 , REFERENCE_1981A80926A75776 , RUST_B11C4C2E3E4C6FD5 , REFERENCE_B11C4C2E3E4C6FD5 , RUST_37DC61A36D0446FA , REFERENCE_37DC61A36D0446FA , RUST_85D986FC2CFF64E7 , REFERENCE_85D986FC2CFF64E7 , RUST_ABC0CD6243A44B46 , REFERENCE_ABC0CD6243A44B46 , RUST_DACF4CF4F921B33C , REFERENCE_DACF4CF4F921B33C , RUST_3DC8A5E909FA32EA , REFERENCE_3DC8A5E909FA32EA , RUST_F4B6E1D094E9C040 , REFERENCE_F4B6E1D094E9C040 , RUST_0A027A7EBF7D570A , REFERENCE_0A027A7EBF7D570A , RUST_19BBF96F084FA2C5 , REFERENCE_19BBF96F084FA2C5 , RUST_1C306E4DC11827A4 , REFERENCE_1C306E4DC11827A4 , RUST_2B50BB17986BD68A , REFERENCE_2B50BB17986BD68A , RUST_3185B9D3D9DE62BC , REFERENCE_3185B9D3D9DE62BC , RUST_34E4E26460AEE1F6 , REFERENCE_34E4E26460AEE1F6 , RUST_60E235F5B81D621C , REFERENCE_60E235F5B81D621C , RUST_70AF2F75B45EF25E , REFERENCE_70AF2F75B45EF25E , RUST_7E16D9439D4F888B , REFERENCE_7E16D9439D4F888B] , } , } ,);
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
