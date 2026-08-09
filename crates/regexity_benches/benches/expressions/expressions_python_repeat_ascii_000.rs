//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_repeat_ascii_000";
regexity::regex!(Native0, "([0-9][0-9,]+[0-9])", dialect = Python);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "([0-9][0-9,]+[0-9])", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "([a-zA-Z0-9_.+-]+@[a-zA-Z0-9-]+\\.[a-zA-Z0-9-.]+)",
    dialect = Python
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "([a-zA-Z0-9_.+-]+@[a-zA-Z0-9-]+\\.[a-zA-Z0-9-.]+)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "(?P<var>\\$\\{(?P<name>[A-Z0-9_]+)\\})",
    dialect = Python
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "(?P<var>\\$\\{(?P<name>[A-Z0-9_]+)\\})",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(?P<start>[a-zA-Z]+)", dialect = Python);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(?P<start>[a-zA-Z]+)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "([0-9]+\\.[0-9]{3}) kB / [0-9]+\\.[0-9]{2} sec \\(([0-9]{1,2}\\.[0-9])%\\)",
    dialect = Python
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "([0-9]+\\.[0-9]{3}) kB / [0-9]+\\.[0-9]{2} sec \\(([0-9]{1,2}\\.[0-9])%\\)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "([0-9]+\\.[0-9]{3}) kB / [0-9]+\\.[0-9]{2} sec",
    dialect = Python
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "([0-9]+\\.[0-9]{3}) kB / [0-9]+\\.[0-9]{2} sec",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "([a-z0-9])([A-Z]+)", dialect = Python);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "([a-z0-9])([A-Z]+)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "([$#@])\\\\(\\\\*)([{:])", dialect = Python);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "([$#@])\\\\(\\\\*)([{:])", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "([A-Z]+)([A-Z][a-z])", dialect = Python);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "([A-Z]+)([A-Z][a-z])", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "([0-9]+)/([1-9][0-9]*)", dialect = Python);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "([0-9]+)/([1-9][0-9]*)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "(?P<major>[0-9]+)\\.(?P<minor>[0-9]+)",
    dialect = Python
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "(?P<major>[0-9]+)\\.(?P<minor>[0-9]+)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "([a-z0-9_.]+)-([a-z0-9_.!+-]+)", dialect = Python);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "([a-z0-9_.]+)-([a-z0-9_.!+-]+)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "([-+.a-z0-9]{2,}):", dialect = Python);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "([-+.a-z0-9]{2,}):", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "(\\})\\\\(\\\\*)([$#@])", dialect = Python);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "(\\})\\\\(\\\\*)([$#@])", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "[a-z0-9][a-z0-9._-]*", dialect = Python);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "[a-z0-9][a-z0-9._-]*", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "[A-Za-z0-9][A-Za-z0-9._-]*", dialect = Python);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "[A-Za-z0-9][A-Za-z0-9._-]*", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "[A-Za-z0-9][A-Za-z0-9_-]*", dialect = Python);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "[A-Za-z0-9][A-Za-z0-9_-]*", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "[A-Za-z0-9][A-Za-z0-9._+-]*", dialect = Python);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "[A-Za-z0-9][A-Za-z0-9._+-]*", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "[a-z0-9][a-z0-9\\-]*[a-z0-9]", dialect = Python);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "[a-z0-9][a-z0-9\\-]*[a-z0-9]", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "[A-Za-z0-9][A-Za-z0-9._-]{0,15}",
    dialect = Python
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "[A-Za-z0-9][A-Za-z0-9._-]{0,15}", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "[\\t ]+\\n", dialect = Python);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "[\\t ]+\\n", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "[0-9]+:[0-9]+", dialect = Python);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "[0-9]+:[0-9]+", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+",
    dialect = Python
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "[a-zA-Z0-9._%+\\-]+@[a-zA-Z0-9.\\-]+\\.[a-zA-Z]{2,}",
    dialect = Python
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "[a-zA-Z0-9._%+\\-]+@[a-zA-Z0-9.\\-]+\\.[a-zA-Z]{2,}",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "[ \\t]*\\n?[ \\t]*<", dialect = Python);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "[ \\t]*\\n?[ \\t]*<", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "[\\t ]*,[\\t ]*", dialect = Python);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "[\\t ]*,[\\t ]*", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\r*\\n", dialect = Python);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\r*\\n", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "-?[0-9a-f]+", dialect = Python);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "-?[0-9a-f]+", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "-?[0-9]+", dialect = Python);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "-?[0-9]+", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "create cron owner routine (?P<name>[a-z0-9][a-z0-9_-]*)",
    dialect = Python
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "create cron owner routine (?P<name>[a-z0-9][a-z0-9_-]*)",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "create lightweight owner routine (?P<name>[a-z0-9][a-z0-9_-]*)",
    dialect = Python
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "create lightweight owner routine (?P<name>[a-z0-9][a-z0-9_-]*)",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "create failing lightweight owner routine (?P<name>[a-z0-9][a-z0-9_-]*)",
    dialect = Python
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "create failing lightweight owner routine (?P<name>[a-z0-9][a-z0-9_-]*)",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2333usize,
        id: "c8f2e6bb393e27a3",
        pattern: "([0-9][0-9,]+[0-9])",
        engine: "Python regex",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/models/clvp/number_normalizer.py#L208",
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
        index: 2549usize,
        id: "a919525e8ab4075a",
        pattern: "([a-zA-Z0-9_.+-]+@[a-zA-Z0-9-]+\\.[a-zA-Z0-9-.]+)",
        engine: "Python re",
        url: "https://github.com/explosion/spaCy/blob/26b4d1dc04a812f426e4bef3e8a1b6f159d6f048/spacy/lang/lex_attrs.py#L8",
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
        index: 1420usize,
        id: "a36216b3c3b66b73",
        pattern: "(?P<var>\\$\\{(?P<name>[A-Z0-9_]+)\\})",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_internal/req/req_file.py#L47",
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
        index: 1415usize,
        id: "a15027d8b27ea352",
        pattern: "(?P<start>[a-zA-Z]+)",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L1674",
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
        index: 2332usize,
        id: "f9689f85d237b69e",
        pattern: "([0-9]+\\.[0-9]{3}) kB / [0-9]+\\.[0-9]{2} sec \\(([0-9]{1,2}\\.[0-9])%\\)",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/downloader/rtmp.py#L44",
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
        index: 2331usize,
        id: "20e8b27f515a7db6",
        pattern: "([0-9]+\\.[0-9]{3}) kB / [0-9]+\\.[0-9]{2} sec",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/downloader/rtmp.py#L70",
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
        index: 2542usize,
        id: "60970e17799bbefa",
        pattern: "([a-z0-9])([A-Z]+)",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/common/dict_transformations.py#L107",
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
        index: 15035usize,
        id: "438ebc4c0cc543b0",
        pattern: "([$#@])\\\\(\\\\*)([{:])",
        engine: "Python re",
        url: "https://github.com/aradi/fypp/blob/fc255be56ee2b0ad5833ecb567a477db2cc61167/src/fypp.py#L135",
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
        index: 2366usize,
        id: "05f4e1020e95a1e0",
        pattern: "([A-Z]+)([A-Z][a-z])",
        engine: "Python re",
        url: "https://github.com/pydantic/pydantic/blob/952c239fadf1f64e5d29cbf15d1696548d8ac53c/pydantic/alias_generators.py#L53",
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
        index: 2326usize,
        id: "c1b0814d6679cc88",
        pattern: "([0-9]+)/([1-9][0-9]*)",
        engine: "Python re",
        url: "https://github.com/sympy/sympy/blob/5746517ff8774ae6a1de9c4addd23be77161c7f8/sympy/conftest.py#L25",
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
        index: 1401usize,
        id: "1bebbc94f23e695b",
        pattern: "(?P<major>[0-9]+)\\.(?P<minor>[0-9]+)",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/packaging/_manylinux.py#L164",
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
        index: 2545usize,
        id: "8cbbebc59ec35e49",
        pattern: "([a-z0-9_.]+)-([a-z0-9_.!+-]+)",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_internal/wheel_builder.py#L29",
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
        index: 15540usize,
        id: "a2eb6bd7576d4afa",
        pattern: "([-+.a-z0-9]{2,}):",
        engine: "Python re",
        url: "https://github.com/qaisamro/Project2TempMon/blob/b73948b7c6353477bc530dcb938709fa0716e125/.local/share/virtualenv/wheel/3.10/image/1/CopyPipInstall/setuptools-59.6.0-py3-none-any/setuptools/package_index.py#L39",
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
        index: 15037usize,
        id: "3d484808ccea48b2",
        pattern: "(\\})\\\\(\\\\*)([$#@])",
        engine: "Python re",
        url: "https://github.com/aradi/fypp/blob/fc255be56ee2b0ad5833ecb567a477db2cc61167/src/fypp.py#L139",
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
        index: 15571usize,
        id: "26184ce3fade9077",
        pattern: "[a-z0-9][a-z0-9._-]*",
        engine: "Python re",
        url: "https://github.com/niallsmart/dhb-ax-buildroot/blob/d1a5d1d36e361bfe6a5312c8c38c22ab50835a2a/tools/dvr_config.py#L22",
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
        index: 15569usize,
        id: "81fbbd5ae9d0ccd7",
        pattern: "[A-Za-z0-9][A-Za-z0-9._-]*",
        engine: "Python re",
        url: "https://github.com/niallsmart/dhb-ax-buildroot/blob/d1a5d1d36e361bfe6a5312c8c38c22ab50835a2a/tools/dvr_config.py#L20",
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
        index: 15565usize,
        id: "87ed32ecdb1818cd",
        pattern: "[A-Za-z0-9][A-Za-z0-9_-]*",
        engine: "Python re",
        url: "https://github.com/niallsmart/dhb-ax-buildroot/blob/d1a5d1d36e361bfe6a5312c8c38c22ab50835a2a/tools/dvr_config.py#L15",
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
        index: 15572usize,
        id: "cf3188ac672988ae",
        pattern: "[A-Za-z0-9][A-Za-z0-9._+-]*",
        engine: "Python re",
        url: "https://github.com/niallsmart/dhb-ax-buildroot/blob/d1a5d1d36e361bfe6a5312c8c38c22ab50835a2a/tools/dvr_config.py#L23",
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
        index: 6138usize,
        id: "10c00853836926dc",
        pattern: "[a-z0-9][a-z0-9\\-]*[a-z0-9]",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/botocore/utils.py#L107",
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
        index: 15570usize,
        id: "e02f082d7b585dcd",
        pattern: "[A-Za-z0-9][A-Za-z0-9._-]{0,15}",
        engine: "Python re",
        url: "https://github.com/niallsmart/dhb-ax-buildroot/blob/d1a5d1d36e361bfe6a5312c8c38c22ab50835a2a/tools/dvr_config.py#L21",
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
        index: 5748usize,
        id: "09b5060a61609bc8",
        pattern: "[\\t ]+\\n",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/linalg/lapack_lite/clapack_scrub.py#L102",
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
        index: 15568usize,
        id: "2c00c433a2463de7",
        pattern: "[0-9]+:[0-9]+",
        engine: "Python re",
        url: "https://github.com/niallsmart/dhb-ax-buildroot/blob/d1a5d1d36e361bfe6a5312c8c38c22ab50835a2a/tools/dvr_config.py#L19",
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
        index: 15283usize,
        id: "7a60c621abac01a8",
        pattern: "[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+",
        engine: "Python re",
        url: "https://github.com/ShaftHQ/SHAFT_ENGINE/blob/e7d329bd3b28c69af8f9b4d63aef9bf99bb9a1fb/chaos-engine/bootstrap.py#L31",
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
        index: 15577usize,
        id: "53ffe9733f3ac50e",
        pattern: "[a-zA-Z0-9._%+\\-]+@[a-zA-Z0-9.\\-]+\\.[a-zA-Z]{2,}",
        engine: "Python re",
        url: "https://github.com/Do-Phan/local-ai-assistant-personal/blob/f74434f7f259119c2e86a8d830c890114720d3e6/backend/rag/preprocessor.py#L109",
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
        index: 15460usize,
        id: "61a5595902842ef0",
        pattern: "[ \\t]*\\n?[ \\t]*<",
        engine: "Python re",
        url: "https://github.com/sunandha2/salary-truth-hyderabad/blob/e33c4faade8f55cb407d9734b939660ab6695b73/venv/Lib/site-packages/mistune/helpers.py#L12",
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
        index: 5747usize,
        id: "e758db62fb85f47b",
        pattern: "[\\t ]*,[\\t ]*",
        engine: "Python re",
        url: "https://github.com/mitmproxy/mitmproxy/blob/2ac5b089d953585c66026a53f678270e094e48e5/mitmproxy/net/http/validate.py#L60",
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
        index: 14904usize,
        id: "5fc9d453b8c5dfa9",
        pattern: "\\r*\\n",
        engine: "Python re",
        url: "https://github.com/philz1337x/clarity-upscaler/blob/cfbdb842c6c839c8e97741722b8cf9a4b7662d98/modules/sysinfo.py#L126",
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
        index: 3357usize,
        id: "0e28ffc745063bd0",
        pattern: "-?[0-9a-f]+",
        engine: "Python re",
        url: "https://github.com/pallets/werkzeug/blob/0005c79e09bae5f4cc2bd8ccd468d7dafe24a455/src/werkzeug/_internal.py#L198",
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
        index: 3352usize,
        id: "2c5418273b3ef474",
        pattern: "-?[0-9]+",
        engine: "Python re",
        url: "https://github.com/pallets/werkzeug/blob/0005c79e09bae5f4cc2bd8ccd468d7dafe24a455/src/werkzeug/_internal.py#L197",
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
        index: 15252usize,
        id: "1b530ae0f7156859",
        pattern: "create cron owner routine (?P<name>[a-z0-9][a-z0-9_-]*)",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L744",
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
        index: 15248usize,
        id: "26de5ae0bfd32123",
        pattern: "create lightweight owner routine (?P<name>[a-z0-9][a-z0-9_-]*)",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L685",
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
        index: 15249usize,
        id: "75ff96f5f25e18cb",
        pattern: "create failing lightweight owner routine (?P<name>[a-z0-9][a-z0-9_-]*)",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L700",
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
    fn setup_native_c8f2e6bb393e27a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C8F2E6BB393E27A3,
        GROUP_NAME,
        "count_python_0_9_0_9_c8f2e6bb393e27a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c8f2e6bb393e27a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c8f2e6bb393e27a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c8f2e6bb393e27a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c8f2e6bb393e27a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c8f2e6bb393e27a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c8f2e6bb393e27a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c8f2e6bb393e27a3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c8f2e6bb393e27a3)]
    #[bench::space_run(args = (8usize), setup = setup_native_c8f2e6bb393e27a3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c8f2e6bb393e27a3)]
    #[bench::alternating(args = (10usize), setup = setup_native_c8f2e6bb393e27a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c8f2e6bb393e27a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c8f2e6bb393e27a3)]
    fn native_c8f2e6bb393e27a3(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c8f2e6bb393e27a3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c8f2e6bb393e27a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C8F2E6BB393E27A3,
        GROUP_NAME,
        "count_rust_0_9_0_9_c8f2e6bb393e27a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c8f2e6bb393e27a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c8f2e6bb393e27a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c8f2e6bb393e27a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c8f2e6bb393e27a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c8f2e6bb393e27a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c8f2e6bb393e27a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c8f2e6bb393e27a3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c8f2e6bb393e27a3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c8f2e6bb393e27a3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c8f2e6bb393e27a3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c8f2e6bb393e27a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c8f2e6bb393e27a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c8f2e6bb393e27a3)]
    fn rust_c8f2e6bb393e27a3(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c8f2e6bb393e27a3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c8f2e6bb393e27a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C8F2E6BB393E27A3,
        GROUP_NAME,
        "count_rust_0_9_0_9_c8f2e6bb393e27a3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c8f2e6bb393e27a3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c8f2e6bb393e27a3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c8f2e6bb393e27a3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c8f2e6bb393e27a3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c8f2e6bb393e27a3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c8f2e6bb393e27a3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c8f2e6bb393e27a3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c8f2e6bb393e27a3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c8f2e6bb393e27a3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c8f2e6bb393e27a3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c8f2e6bb393e27a3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c8f2e6bb393e27a3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c8f2e6bb393e27a3)]
    fn reference_c8f2e6bb393e27a3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c8f2e6bb393e27a3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a919525e8ab4075a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A919525E8AB4075A,
        GROUP_NAME,
        "count_python_a_za_z0_9_a919525e8ab4075a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a919525e8ab4075a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a919525e8ab4075a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a919525e8ab4075a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a919525e8ab4075a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a919525e8ab4075a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a919525e8ab4075a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a919525e8ab4075a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a919525e8ab4075a)]
    #[bench::space_run(args = (8usize), setup = setup_native_a919525e8ab4075a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a919525e8ab4075a)]
    #[bench::alternating(args = (10usize), setup = setup_native_a919525e8ab4075a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a919525e8ab4075a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a919525e8ab4075a)]
    fn native_a919525e8ab4075a(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a919525e8ab4075a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a919525e8ab4075a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A919525E8AB4075A,
        GROUP_NAME,
        "count_rust_a_za_z0_9_a919525e8ab4075a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a919525e8ab4075a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a919525e8ab4075a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a919525e8ab4075a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a919525e8ab4075a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a919525e8ab4075a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a919525e8ab4075a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a919525e8ab4075a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a919525e8ab4075a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a919525e8ab4075a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a919525e8ab4075a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a919525e8ab4075a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a919525e8ab4075a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a919525e8ab4075a)]
    fn rust_a919525e8ab4075a(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a919525e8ab4075a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a919525e8ab4075a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A919525E8AB4075A,
        GROUP_NAME,
        "count_rust_a_za_z0_9_a919525e8ab4075a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a919525e8ab4075a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a919525e8ab4075a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a919525e8ab4075a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a919525e8ab4075a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a919525e8ab4075a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a919525e8ab4075a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a919525e8ab4075a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a919525e8ab4075a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a919525e8ab4075a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a919525e8ab4075a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a919525e8ab4075a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a919525e8ab4075a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a919525e8ab4075a)]
    fn reference_a919525e8ab4075a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a919525e8ab4075a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a36216b3c3b66b73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A36216B3C3B66B73,
        GROUP_NAME,
        "count_rust_p_var_p_name_a36216b3c3b66b73"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a36216b3c3b66b73)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a36216b3c3b66b73)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a36216b3c3b66b73)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a36216b3c3b66b73)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a36216b3c3b66b73)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a36216b3c3b66b73)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a36216b3c3b66b73)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a36216b3c3b66b73)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a36216b3c3b66b73)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a36216b3c3b66b73)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a36216b3c3b66b73)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a36216b3c3b66b73)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a36216b3c3b66b73)]
    fn rust_a36216b3c3b66b73(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a36216b3c3b66b73"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a36216b3c3b66b73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A36216B3C3B66B73,
        GROUP_NAME,
        "count_rust_p_var_p_name_a36216b3c3b66b73"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a36216b3c3b66b73)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a36216b3c3b66b73)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a36216b3c3b66b73)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a36216b3c3b66b73)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a36216b3c3b66b73)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a36216b3c3b66b73)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a36216b3c3b66b73)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a36216b3c3b66b73)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a36216b3c3b66b73)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a36216b3c3b66b73)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a36216b3c3b66b73)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a36216b3c3b66b73)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a36216b3c3b66b73)]
    fn reference_a36216b3c3b66b73(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a36216b3c3b66b73"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a15027d8b27ea352(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A15027D8B27EA352,
        GROUP_NAME,
        "count_python_p_start_a_za_a15027d8b27ea352"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a15027d8b27ea352)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a15027d8b27ea352)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a15027d8b27ea352)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a15027d8b27ea352)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a15027d8b27ea352)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a15027d8b27ea352)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a15027d8b27ea352)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a15027d8b27ea352)]
    #[bench::space_run(args = (8usize), setup = setup_native_a15027d8b27ea352)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a15027d8b27ea352)]
    #[bench::alternating(args = (10usize), setup = setup_native_a15027d8b27ea352)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a15027d8b27ea352)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a15027d8b27ea352)]
    fn native_a15027d8b27ea352(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a15027d8b27ea352"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a15027d8b27ea352(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A15027D8B27EA352,
        GROUP_NAME,
        "count_rust_p_start_a_za_a15027d8b27ea352"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a15027d8b27ea352)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a15027d8b27ea352)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a15027d8b27ea352)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a15027d8b27ea352)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a15027d8b27ea352)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a15027d8b27ea352)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a15027d8b27ea352)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a15027d8b27ea352)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a15027d8b27ea352)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a15027d8b27ea352)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a15027d8b27ea352)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a15027d8b27ea352)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a15027d8b27ea352)]
    fn rust_a15027d8b27ea352(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a15027d8b27ea352"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a15027d8b27ea352(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A15027D8B27EA352,
        GROUP_NAME,
        "count_rust_p_start_a_za_a15027d8b27ea352"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a15027d8b27ea352)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a15027d8b27ea352)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a15027d8b27ea352)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a15027d8b27ea352)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a15027d8b27ea352)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a15027d8b27ea352)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a15027d8b27ea352)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a15027d8b27ea352)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a15027d8b27ea352)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a15027d8b27ea352)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a15027d8b27ea352)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a15027d8b27ea352)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a15027d8b27ea352)]
    fn reference_a15027d8b27ea352(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a15027d8b27ea352"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f9689f85d237b69e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F9689F85D237B69E,
        GROUP_NAME,
        "count_rust_0_9_0_9_f9689f85d237b69e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f9689f85d237b69e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f9689f85d237b69e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f9689f85d237b69e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f9689f85d237b69e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f9689f85d237b69e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f9689f85d237b69e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f9689f85d237b69e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f9689f85d237b69e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f9689f85d237b69e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f9689f85d237b69e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f9689f85d237b69e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f9689f85d237b69e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f9689f85d237b69e)]
    fn rust_f9689f85d237b69e(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f9689f85d237b69e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f9689f85d237b69e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F9689F85D237B69E,
        GROUP_NAME,
        "count_rust_0_9_0_9_f9689f85d237b69e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f9689f85d237b69e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f9689f85d237b69e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f9689f85d237b69e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f9689f85d237b69e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f9689f85d237b69e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f9689f85d237b69e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f9689f85d237b69e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f9689f85d237b69e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f9689f85d237b69e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f9689f85d237b69e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f9689f85d237b69e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f9689f85d237b69e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f9689f85d237b69e)]
    fn reference_f9689f85d237b69e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f9689f85d237b69e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_20e8b27f515a7db6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_20E8B27F515A7DB6,
        GROUP_NAME,
        "count_rust_0_9_0_9_20e8b27f515a7db6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_20e8b27f515a7db6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_20e8b27f515a7db6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_20e8b27f515a7db6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_20e8b27f515a7db6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_20e8b27f515a7db6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_20e8b27f515a7db6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_20e8b27f515a7db6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_20e8b27f515a7db6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_20e8b27f515a7db6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_20e8b27f515a7db6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_20e8b27f515a7db6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_20e8b27f515a7db6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_20e8b27f515a7db6)]
    fn rust_20e8b27f515a7db6(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_20e8b27f515a7db6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_20e8b27f515a7db6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_20E8B27F515A7DB6,
        GROUP_NAME,
        "count_rust_0_9_0_9_20e8b27f515a7db6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_20e8b27f515a7db6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_20e8b27f515a7db6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_20e8b27f515a7db6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_20e8b27f515a7db6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_20e8b27f515a7db6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_20e8b27f515a7db6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_20e8b27f515a7db6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_20e8b27f515a7db6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_20e8b27f515a7db6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_20e8b27f515a7db6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_20e8b27f515a7db6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_20e8b27f515a7db6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_20e8b27f515a7db6)]
    fn reference_20e8b27f515a7db6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_20e8b27f515a7db6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_60970e17799bbefa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_60970E17799BBEFA,
        GROUP_NAME,
        "count_python_a_z0_9_a_60970e17799bbefa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_60970e17799bbefa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_60970e17799bbefa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_60970e17799bbefa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_60970e17799bbefa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_60970e17799bbefa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_60970e17799bbefa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_60970e17799bbefa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_60970e17799bbefa)]
    #[bench::space_run(args = (8usize), setup = setup_native_60970e17799bbefa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_60970e17799bbefa)]
    #[bench::alternating(args = (10usize), setup = setup_native_60970e17799bbefa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_60970e17799bbefa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_60970e17799bbefa)]
    fn native_60970e17799bbefa(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_60970e17799bbefa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_60970e17799bbefa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_60970E17799BBEFA,
        GROUP_NAME,
        "count_rust_a_z0_9_a_60970e17799bbefa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_60970e17799bbefa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_60970e17799bbefa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_60970e17799bbefa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_60970e17799bbefa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_60970e17799bbefa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_60970e17799bbefa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_60970e17799bbefa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_60970e17799bbefa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_60970e17799bbefa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_60970e17799bbefa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_60970e17799bbefa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_60970e17799bbefa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_60970e17799bbefa)]
    fn rust_60970e17799bbefa(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_60970e17799bbefa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_60970e17799bbefa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_60970E17799BBEFA,
        GROUP_NAME,
        "count_rust_a_z0_9_a_60970e17799bbefa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_60970e17799bbefa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_60970e17799bbefa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_60970e17799bbefa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_60970e17799bbefa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_60970e17799bbefa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_60970e17799bbefa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_60970e17799bbefa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_60970e17799bbefa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_60970e17799bbefa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_60970e17799bbefa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_60970e17799bbefa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_60970e17799bbefa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_60970e17799bbefa)]
    fn reference_60970e17799bbefa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_60970e17799bbefa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_438ebc4c0cc543b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_438EBC4C0CC543B0,
        GROUP_NAME,
        "count_python_pattern_438ebc4c0cc543b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_438ebc4c0cc543b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_438ebc4c0cc543b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_438ebc4c0cc543b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_438ebc4c0cc543b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_438ebc4c0cc543b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_438ebc4c0cc543b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_438ebc4c0cc543b0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_438ebc4c0cc543b0)]
    #[bench::space_run(args = (8usize), setup = setup_native_438ebc4c0cc543b0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_438ebc4c0cc543b0)]
    #[bench::alternating(args = (10usize), setup = setup_native_438ebc4c0cc543b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_438ebc4c0cc543b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_438ebc4c0cc543b0)]
    fn native_438ebc4c0cc543b0(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_438ebc4c0cc543b0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_438ebc4c0cc543b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_438EBC4C0CC543B0,
        GROUP_NAME,
        "count_rust_pattern_438ebc4c0cc543b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_438ebc4c0cc543b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_438ebc4c0cc543b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_438ebc4c0cc543b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_438ebc4c0cc543b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_438ebc4c0cc543b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_438ebc4c0cc543b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_438ebc4c0cc543b0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_438ebc4c0cc543b0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_438ebc4c0cc543b0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_438ebc4c0cc543b0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_438ebc4c0cc543b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_438ebc4c0cc543b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_438ebc4c0cc543b0)]
    fn rust_438ebc4c0cc543b0(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_438ebc4c0cc543b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_438ebc4c0cc543b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_438EBC4C0CC543B0,
        GROUP_NAME,
        "count_rust_pattern_438ebc4c0cc543b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_438ebc4c0cc543b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_438ebc4c0cc543b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_438ebc4c0cc543b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_438ebc4c0cc543b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_438ebc4c0cc543b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_438ebc4c0cc543b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_438ebc4c0cc543b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_438ebc4c0cc543b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_438ebc4c0cc543b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_438ebc4c0cc543b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_438ebc4c0cc543b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_438ebc4c0cc543b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_438ebc4c0cc543b0)]
    fn reference_438ebc4c0cc543b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_438ebc4c0cc543b0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_05f4e1020e95a1e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_05F4E1020E95A1E0,
        GROUP_NAME,
        "count_python_a_z_a_z_05f4e1020e95a1e0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_05f4e1020e95a1e0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_05f4e1020e95a1e0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_05f4e1020e95a1e0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_05f4e1020e95a1e0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_05f4e1020e95a1e0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_05f4e1020e95a1e0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_05f4e1020e95a1e0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_05f4e1020e95a1e0)]
    #[bench::space_run(args = (8usize), setup = setup_native_05f4e1020e95a1e0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_05f4e1020e95a1e0)]
    #[bench::alternating(args = (10usize), setup = setup_native_05f4e1020e95a1e0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_05f4e1020e95a1e0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_05f4e1020e95a1e0)]
    fn native_05f4e1020e95a1e0(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_05f4e1020e95a1e0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_05f4e1020e95a1e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_05F4E1020E95A1E0,
        GROUP_NAME,
        "count_rust_a_z_a_z_05f4e1020e95a1e0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_05f4e1020e95a1e0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_05f4e1020e95a1e0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_05f4e1020e95a1e0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_05f4e1020e95a1e0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_05f4e1020e95a1e0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_05f4e1020e95a1e0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_05f4e1020e95a1e0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_05f4e1020e95a1e0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_05f4e1020e95a1e0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_05f4e1020e95a1e0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_05f4e1020e95a1e0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_05f4e1020e95a1e0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_05f4e1020e95a1e0)]
    fn rust_05f4e1020e95a1e0(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_05f4e1020e95a1e0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_05f4e1020e95a1e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_05F4E1020E95A1E0,
        GROUP_NAME,
        "count_rust_a_z_a_z_05f4e1020e95a1e0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_05f4e1020e95a1e0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_05f4e1020e95a1e0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_05f4e1020e95a1e0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_05f4e1020e95a1e0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_05f4e1020e95a1e0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_05f4e1020e95a1e0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_05f4e1020e95a1e0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_05f4e1020e95a1e0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_05f4e1020e95a1e0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_05f4e1020e95a1e0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_05f4e1020e95a1e0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_05f4e1020e95a1e0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_05f4e1020e95a1e0)]
    fn reference_05f4e1020e95a1e0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_05f4e1020e95a1e0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c1b0814d6679cc88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C1B0814D6679CC88,
        GROUP_NAME,
        "count_python_0_9_1_9_c1b0814d6679cc88"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c1b0814d6679cc88)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c1b0814d6679cc88)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c1b0814d6679cc88)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c1b0814d6679cc88)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c1b0814d6679cc88)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c1b0814d6679cc88)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c1b0814d6679cc88)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c1b0814d6679cc88)]
    #[bench::space_run(args = (8usize), setup = setup_native_c1b0814d6679cc88)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c1b0814d6679cc88)]
    #[bench::alternating(args = (10usize), setup = setup_native_c1b0814d6679cc88)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c1b0814d6679cc88)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c1b0814d6679cc88)]
    fn native_c1b0814d6679cc88(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c1b0814d6679cc88"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c1b0814d6679cc88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C1B0814D6679CC88,
        GROUP_NAME,
        "count_rust_0_9_1_9_c1b0814d6679cc88"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c1b0814d6679cc88)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c1b0814d6679cc88)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c1b0814d6679cc88)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c1b0814d6679cc88)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c1b0814d6679cc88)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c1b0814d6679cc88)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c1b0814d6679cc88)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c1b0814d6679cc88)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c1b0814d6679cc88)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c1b0814d6679cc88)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c1b0814d6679cc88)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c1b0814d6679cc88)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c1b0814d6679cc88)]
    fn rust_c1b0814d6679cc88(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c1b0814d6679cc88"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c1b0814d6679cc88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C1B0814D6679CC88,
        GROUP_NAME,
        "count_rust_0_9_1_9_c1b0814d6679cc88"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c1b0814d6679cc88)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c1b0814d6679cc88)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c1b0814d6679cc88)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c1b0814d6679cc88)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c1b0814d6679cc88)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c1b0814d6679cc88)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c1b0814d6679cc88)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c1b0814d6679cc88)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c1b0814d6679cc88)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c1b0814d6679cc88)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c1b0814d6679cc88)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c1b0814d6679cc88)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c1b0814d6679cc88)]
    fn reference_c1b0814d6679cc88(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c1b0814d6679cc88"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1bebbc94f23e695b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1BEBBC94F23E695B,
        GROUP_NAME,
        "count_rust_p_major_0_9_1bebbc94f23e695b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1bebbc94f23e695b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1bebbc94f23e695b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1bebbc94f23e695b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1bebbc94f23e695b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1bebbc94f23e695b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1bebbc94f23e695b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1bebbc94f23e695b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1bebbc94f23e695b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1bebbc94f23e695b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1bebbc94f23e695b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1bebbc94f23e695b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1bebbc94f23e695b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1bebbc94f23e695b)]
    fn rust_1bebbc94f23e695b(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1bebbc94f23e695b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1bebbc94f23e695b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1BEBBC94F23E695B,
        GROUP_NAME,
        "count_rust_p_major_0_9_1bebbc94f23e695b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1bebbc94f23e695b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1bebbc94f23e695b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1bebbc94f23e695b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1bebbc94f23e695b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1bebbc94f23e695b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1bebbc94f23e695b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1bebbc94f23e695b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1bebbc94f23e695b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1bebbc94f23e695b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1bebbc94f23e695b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1bebbc94f23e695b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1bebbc94f23e695b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1bebbc94f23e695b)]
    fn reference_1bebbc94f23e695b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1bebbc94f23e695b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8cbbebc59ec35e49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8CBBEBC59EC35E49,
        GROUP_NAME,
        "count_rust_a_z0_9_a_8cbbebc59ec35e49"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8cbbebc59ec35e49)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8cbbebc59ec35e49)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8cbbebc59ec35e49)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8cbbebc59ec35e49)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8cbbebc59ec35e49)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8cbbebc59ec35e49)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8cbbebc59ec35e49)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8cbbebc59ec35e49)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8cbbebc59ec35e49)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8cbbebc59ec35e49)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8cbbebc59ec35e49)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8cbbebc59ec35e49)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8cbbebc59ec35e49)]
    fn rust_8cbbebc59ec35e49(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8cbbebc59ec35e49"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8cbbebc59ec35e49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8CBBEBC59EC35E49,
        GROUP_NAME,
        "count_rust_a_z0_9_a_8cbbebc59ec35e49"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8cbbebc59ec35e49)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8cbbebc59ec35e49)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8cbbebc59ec35e49)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8cbbebc59ec35e49)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8cbbebc59ec35e49)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8cbbebc59ec35e49)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8cbbebc59ec35e49)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8cbbebc59ec35e49)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8cbbebc59ec35e49)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8cbbebc59ec35e49)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8cbbebc59ec35e49)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8cbbebc59ec35e49)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8cbbebc59ec35e49)]
    fn reference_8cbbebc59ec35e49(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8cbbebc59ec35e49"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a2eb6bd7576d4afa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A2EB6BD7576D4AFA,
        GROUP_NAME,
        "count_python_a_z0_9_2_a2eb6bd7576d4afa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a2eb6bd7576d4afa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a2eb6bd7576d4afa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a2eb6bd7576d4afa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a2eb6bd7576d4afa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a2eb6bd7576d4afa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a2eb6bd7576d4afa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a2eb6bd7576d4afa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a2eb6bd7576d4afa)]
    #[bench::space_run(args = (8usize), setup = setup_native_a2eb6bd7576d4afa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a2eb6bd7576d4afa)]
    #[bench::alternating(args = (10usize), setup = setup_native_a2eb6bd7576d4afa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a2eb6bd7576d4afa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a2eb6bd7576d4afa)]
    fn native_a2eb6bd7576d4afa(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a2eb6bd7576d4afa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a2eb6bd7576d4afa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A2EB6BD7576D4AFA,
        GROUP_NAME,
        "count_rust_a_z0_9_2_a2eb6bd7576d4afa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a2eb6bd7576d4afa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a2eb6bd7576d4afa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a2eb6bd7576d4afa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a2eb6bd7576d4afa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a2eb6bd7576d4afa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a2eb6bd7576d4afa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a2eb6bd7576d4afa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a2eb6bd7576d4afa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a2eb6bd7576d4afa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a2eb6bd7576d4afa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a2eb6bd7576d4afa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a2eb6bd7576d4afa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a2eb6bd7576d4afa)]
    fn rust_a2eb6bd7576d4afa(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a2eb6bd7576d4afa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a2eb6bd7576d4afa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A2EB6BD7576D4AFA,
        GROUP_NAME,
        "count_rust_a_z0_9_2_a2eb6bd7576d4afa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a2eb6bd7576d4afa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a2eb6bd7576d4afa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a2eb6bd7576d4afa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a2eb6bd7576d4afa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a2eb6bd7576d4afa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a2eb6bd7576d4afa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a2eb6bd7576d4afa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a2eb6bd7576d4afa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a2eb6bd7576d4afa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a2eb6bd7576d4afa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a2eb6bd7576d4afa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a2eb6bd7576d4afa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a2eb6bd7576d4afa)]
    fn reference_a2eb6bd7576d4afa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a2eb6bd7576d4afa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3d484808ccea48b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3D484808CCEA48B2,
        GROUP_NAME,
        "count_rust_pattern_3d484808ccea48b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3d484808ccea48b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3d484808ccea48b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3d484808ccea48b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3d484808ccea48b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3d484808ccea48b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3d484808ccea48b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3d484808ccea48b2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3d484808ccea48b2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3d484808ccea48b2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3d484808ccea48b2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3d484808ccea48b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3d484808ccea48b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3d484808ccea48b2)]
    fn rust_3d484808ccea48b2(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3d484808ccea48b2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3d484808ccea48b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3D484808CCEA48B2,
        GROUP_NAME,
        "count_rust_pattern_3d484808ccea48b2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3d484808ccea48b2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3d484808ccea48b2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3d484808ccea48b2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3d484808ccea48b2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3d484808ccea48b2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3d484808ccea48b2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3d484808ccea48b2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3d484808ccea48b2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3d484808ccea48b2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3d484808ccea48b2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3d484808ccea48b2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3d484808ccea48b2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3d484808ccea48b2)]
    fn reference_3d484808ccea48b2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3d484808ccea48b2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_26184ce3fade9077(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_26184CE3FADE9077,
        GROUP_NAME,
        "count_rust_a_z0_9_a_26184ce3fade9077"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_26184ce3fade9077)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_26184ce3fade9077)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_26184ce3fade9077)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_26184ce3fade9077)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_26184ce3fade9077)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_26184ce3fade9077)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_26184ce3fade9077)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_26184ce3fade9077)]
    #[bench::space_run(args = (8usize), setup = setup_rust_26184ce3fade9077)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_26184ce3fade9077)]
    #[bench::alternating(args = (10usize), setup = setup_rust_26184ce3fade9077)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_26184ce3fade9077)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_26184ce3fade9077)]
    fn rust_26184ce3fade9077(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_26184ce3fade9077"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_26184ce3fade9077(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_26184CE3FADE9077,
        GROUP_NAME,
        "count_rust_a_z0_9_a_26184ce3fade9077"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_26184ce3fade9077)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_26184ce3fade9077)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_26184ce3fade9077)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_26184ce3fade9077)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_26184ce3fade9077)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_26184ce3fade9077)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_26184ce3fade9077)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_26184ce3fade9077)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_26184ce3fade9077)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_26184ce3fade9077)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_26184ce3fade9077)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_26184ce3fade9077)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_26184ce3fade9077)]
    fn reference_26184ce3fade9077(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_26184ce3fade9077"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_81fbbd5ae9d0ccd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_81FBBD5AE9D0CCD7,
        GROUP_NAME,
        "count_rust_a_za_z0_9_81fbbd5ae9d0ccd7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_81fbbd5ae9d0ccd7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_81fbbd5ae9d0ccd7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_81fbbd5ae9d0ccd7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_81fbbd5ae9d0ccd7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_81fbbd5ae9d0ccd7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_81fbbd5ae9d0ccd7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_81fbbd5ae9d0ccd7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_81fbbd5ae9d0ccd7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_81fbbd5ae9d0ccd7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_81fbbd5ae9d0ccd7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_81fbbd5ae9d0ccd7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_81fbbd5ae9d0ccd7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_81fbbd5ae9d0ccd7)]
    fn rust_81fbbd5ae9d0ccd7(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_81fbbd5ae9d0ccd7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_81fbbd5ae9d0ccd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_81FBBD5AE9D0CCD7,
        GROUP_NAME,
        "count_rust_a_za_z0_9_81fbbd5ae9d0ccd7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_81fbbd5ae9d0ccd7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_81fbbd5ae9d0ccd7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_81fbbd5ae9d0ccd7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_81fbbd5ae9d0ccd7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_81fbbd5ae9d0ccd7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_81fbbd5ae9d0ccd7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_81fbbd5ae9d0ccd7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_81fbbd5ae9d0ccd7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_81fbbd5ae9d0ccd7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_81fbbd5ae9d0ccd7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_81fbbd5ae9d0ccd7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_81fbbd5ae9d0ccd7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_81fbbd5ae9d0ccd7)]
    fn reference_81fbbd5ae9d0ccd7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_81fbbd5ae9d0ccd7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_87ed32ecdb1818cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_87ED32ECDB1818CD,
        GROUP_NAME,
        "count_rust_a_za_z0_9_87ed32ecdb1818cd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_87ed32ecdb1818cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_87ed32ecdb1818cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_87ed32ecdb1818cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_87ed32ecdb1818cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_87ed32ecdb1818cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_87ed32ecdb1818cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_87ed32ecdb1818cd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_87ed32ecdb1818cd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_87ed32ecdb1818cd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_87ed32ecdb1818cd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_87ed32ecdb1818cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_87ed32ecdb1818cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_87ed32ecdb1818cd)]
    fn rust_87ed32ecdb1818cd(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_87ed32ecdb1818cd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_87ed32ecdb1818cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_87ED32ECDB1818CD,
        GROUP_NAME,
        "count_rust_a_za_z0_9_87ed32ecdb1818cd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_87ed32ecdb1818cd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_87ed32ecdb1818cd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_87ed32ecdb1818cd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_87ed32ecdb1818cd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_87ed32ecdb1818cd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_87ed32ecdb1818cd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_87ed32ecdb1818cd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_87ed32ecdb1818cd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_87ed32ecdb1818cd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_87ed32ecdb1818cd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_87ed32ecdb1818cd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_87ed32ecdb1818cd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_87ed32ecdb1818cd)]
    fn reference_87ed32ecdb1818cd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_87ed32ecdb1818cd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf3188ac672988ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CF3188AC672988AE,
        GROUP_NAME,
        "count_rust_a_za_z0_9_cf3188ac672988ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cf3188ac672988ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf3188ac672988ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf3188ac672988ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf3188ac672988ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf3188ac672988ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf3188ac672988ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf3188ac672988ae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf3188ac672988ae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf3188ac672988ae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf3188ac672988ae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf3188ac672988ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf3188ac672988ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf3188ac672988ae)]
    fn rust_cf3188ac672988ae(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf3188ac672988ae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf3188ac672988ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF3188AC672988AE,
        GROUP_NAME,
        "count_rust_a_za_z0_9_cf3188ac672988ae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf3188ac672988ae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf3188ac672988ae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf3188ac672988ae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf3188ac672988ae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf3188ac672988ae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf3188ac672988ae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf3188ac672988ae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf3188ac672988ae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf3188ac672988ae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf3188ac672988ae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf3188ac672988ae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf3188ac672988ae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf3188ac672988ae)]
    fn reference_cf3188ac672988ae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf3188ac672988ae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_10c00853836926dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_10C00853836926DC,
        GROUP_NAME,
        "count_rust_a_z0_9_a_10c00853836926dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_10c00853836926dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_10c00853836926dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_10c00853836926dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_10c00853836926dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_10c00853836926dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_10c00853836926dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_10c00853836926dc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_10c00853836926dc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_10c00853836926dc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_10c00853836926dc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_10c00853836926dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_10c00853836926dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_10c00853836926dc)]
    fn rust_10c00853836926dc(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_10c00853836926dc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_10c00853836926dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_10C00853836926DC,
        GROUP_NAME,
        "count_rust_a_z0_9_a_10c00853836926dc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_10c00853836926dc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_10c00853836926dc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_10c00853836926dc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_10c00853836926dc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_10c00853836926dc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_10c00853836926dc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_10c00853836926dc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_10c00853836926dc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_10c00853836926dc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_10c00853836926dc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_10c00853836926dc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_10c00853836926dc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_10c00853836926dc)]
    fn reference_10c00853836926dc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_10c00853836926dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e02f082d7b585dcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E02F082D7B585DCD,
        GROUP_NAME,
        "count_rust_a_za_z0_9_e02f082d7b585dcd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e02f082d7b585dcd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e02f082d7b585dcd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e02f082d7b585dcd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e02f082d7b585dcd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e02f082d7b585dcd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e02f082d7b585dcd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e02f082d7b585dcd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e02f082d7b585dcd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e02f082d7b585dcd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e02f082d7b585dcd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e02f082d7b585dcd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e02f082d7b585dcd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e02f082d7b585dcd)]
    fn rust_e02f082d7b585dcd(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e02f082d7b585dcd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e02f082d7b585dcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E02F082D7B585DCD,
        GROUP_NAME,
        "count_rust_a_za_z0_9_e02f082d7b585dcd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e02f082d7b585dcd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e02f082d7b585dcd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e02f082d7b585dcd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e02f082d7b585dcd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e02f082d7b585dcd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e02f082d7b585dcd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e02f082d7b585dcd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e02f082d7b585dcd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e02f082d7b585dcd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e02f082d7b585dcd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e02f082d7b585dcd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e02f082d7b585dcd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e02f082d7b585dcd)]
    fn reference_e02f082d7b585dcd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e02f082d7b585dcd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09b5060a61609bc8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_09B5060A61609BC8, GROUP_NAME, "count_rust_t_n_09b5060a61609bc8")]
    #[bench::empty(args = (0usize), setup = setup_rust_09b5060a61609bc8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09b5060a61609bc8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09b5060a61609bc8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09b5060a61609bc8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09b5060a61609bc8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09b5060a61609bc8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09b5060a61609bc8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09b5060a61609bc8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09b5060a61609bc8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09b5060a61609bc8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09b5060a61609bc8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09b5060a61609bc8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09b5060a61609bc8)]
    fn rust_09b5060a61609bc8(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09b5060a61609bc8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09b5060a61609bc8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09B5060A61609BC8,
        GROUP_NAME,
        "count_rust_t_n_09b5060a61609bc8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09b5060a61609bc8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09b5060a61609bc8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09b5060a61609bc8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09b5060a61609bc8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09b5060a61609bc8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09b5060a61609bc8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09b5060a61609bc8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09b5060a61609bc8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09b5060a61609bc8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09b5060a61609bc8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09b5060a61609bc8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09b5060a61609bc8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09b5060a61609bc8)]
    fn reference_09b5060a61609bc8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09b5060a61609bc8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2c00c433a2463de7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2C00C433A2463DE7,
        GROUP_NAME,
        "count_rust_0_9_0_9_2c00c433a2463de7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2c00c433a2463de7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2c00c433a2463de7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2c00c433a2463de7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2c00c433a2463de7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2c00c433a2463de7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2c00c433a2463de7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2c00c433a2463de7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2c00c433a2463de7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2c00c433a2463de7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2c00c433a2463de7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2c00c433a2463de7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2c00c433a2463de7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2c00c433a2463de7)]
    fn rust_2c00c433a2463de7(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2c00c433a2463de7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2c00c433a2463de7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2C00C433A2463DE7,
        GROUP_NAME,
        "count_rust_0_9_0_9_2c00c433a2463de7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2c00c433a2463de7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2c00c433a2463de7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2c00c433a2463de7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2c00c433a2463de7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2c00c433a2463de7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2c00c433a2463de7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2c00c433a2463de7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2c00c433a2463de7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2c00c433a2463de7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2c00c433a2463de7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2c00c433a2463de7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2c00c433a2463de7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2c00c433a2463de7)]
    fn reference_2c00c433a2463de7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2c00c433a2463de7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7a60c621abac01a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7A60C621ABAC01A8,
        GROUP_NAME,
        "count_rust_a_za_z0_9_7a60c621abac01a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7a60c621abac01a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7a60c621abac01a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7a60c621abac01a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7a60c621abac01a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7a60c621abac01a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7a60c621abac01a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7a60c621abac01a8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7a60c621abac01a8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7a60c621abac01a8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7a60c621abac01a8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7a60c621abac01a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7a60c621abac01a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7a60c621abac01a8)]
    fn rust_7a60c621abac01a8(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7a60c621abac01a8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a60c621abac01a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A60C621ABAC01A8,
        GROUP_NAME,
        "count_rust_a_za_z0_9_7a60c621abac01a8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a60c621abac01a8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a60c621abac01a8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a60c621abac01a8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a60c621abac01a8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a60c621abac01a8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a60c621abac01a8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a60c621abac01a8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a60c621abac01a8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a60c621abac01a8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a60c621abac01a8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a60c621abac01a8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a60c621abac01a8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a60c621abac01a8)]
    fn reference_7a60c621abac01a8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a60c621abac01a8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_53ffe9733f3ac50e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_53FFE9733F3AC50E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_53ffe9733f3ac50e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_53ffe9733f3ac50e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_53ffe9733f3ac50e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_53ffe9733f3ac50e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_53ffe9733f3ac50e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_53ffe9733f3ac50e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_53ffe9733f3ac50e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_53ffe9733f3ac50e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_53ffe9733f3ac50e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_53ffe9733f3ac50e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_53ffe9733f3ac50e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_53ffe9733f3ac50e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_53ffe9733f3ac50e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_53ffe9733f3ac50e)]
    fn rust_53ffe9733f3ac50e(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_53ffe9733f3ac50e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_53ffe9733f3ac50e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_53FFE9733F3AC50E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_53ffe9733f3ac50e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_53ffe9733f3ac50e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_53ffe9733f3ac50e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_53ffe9733f3ac50e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_53ffe9733f3ac50e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_53ffe9733f3ac50e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_53ffe9733f3ac50e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_53ffe9733f3ac50e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_53ffe9733f3ac50e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_53ffe9733f3ac50e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_53ffe9733f3ac50e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_53ffe9733f3ac50e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_53ffe9733f3ac50e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_53ffe9733f3ac50e)]
    fn reference_53ffe9733f3ac50e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_53ffe9733f3ac50e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_61a5595902842ef0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_61A5595902842EF0, GROUP_NAME, "count_rust_t_n_t_61a5595902842ef0")]
    #[bench::empty(args = (0usize), setup = setup_rust_61a5595902842ef0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_61a5595902842ef0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_61a5595902842ef0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_61a5595902842ef0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_61a5595902842ef0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_61a5595902842ef0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_61a5595902842ef0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_61a5595902842ef0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_61a5595902842ef0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_61a5595902842ef0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_61a5595902842ef0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_61a5595902842ef0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_61a5595902842ef0)]
    fn rust_61a5595902842ef0(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_61a5595902842ef0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_61a5595902842ef0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_61A5595902842EF0,
        GROUP_NAME,
        "count_rust_t_n_t_61a5595902842ef0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_61a5595902842ef0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_61a5595902842ef0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_61a5595902842ef0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_61a5595902842ef0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_61a5595902842ef0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_61a5595902842ef0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_61a5595902842ef0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_61a5595902842ef0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_61a5595902842ef0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_61a5595902842ef0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_61a5595902842ef0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_61a5595902842ef0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_61a5595902842ef0)]
    fn reference_61a5595902842ef0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_61a5595902842ef0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e758db62fb85f47b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E758DB62FB85F47B, GROUP_NAME, "count_rust_t_t_e758db62fb85f47b")]
    #[bench::empty(args = (0usize), setup = setup_rust_e758db62fb85f47b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e758db62fb85f47b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e758db62fb85f47b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e758db62fb85f47b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e758db62fb85f47b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e758db62fb85f47b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e758db62fb85f47b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e758db62fb85f47b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e758db62fb85f47b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e758db62fb85f47b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e758db62fb85f47b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e758db62fb85f47b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e758db62fb85f47b)]
    fn rust_e758db62fb85f47b(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e758db62fb85f47b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e758db62fb85f47b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E758DB62FB85F47B,
        GROUP_NAME,
        "count_rust_t_t_e758db62fb85f47b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e758db62fb85f47b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e758db62fb85f47b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e758db62fb85f47b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e758db62fb85f47b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e758db62fb85f47b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e758db62fb85f47b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e758db62fb85f47b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e758db62fb85f47b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e758db62fb85f47b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e758db62fb85f47b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e758db62fb85f47b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e758db62fb85f47b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e758db62fb85f47b)]
    fn reference_e758db62fb85f47b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e758db62fb85f47b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5fc9d453b8c5dfa9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5FC9D453B8C5DFA9, GROUP_NAME, "count_rust_r_n_5fc9d453b8c5dfa9")]
    #[bench::empty(args = (0usize), setup = setup_rust_5fc9d453b8c5dfa9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5fc9d453b8c5dfa9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5fc9d453b8c5dfa9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5fc9d453b8c5dfa9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5fc9d453b8c5dfa9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5fc9d453b8c5dfa9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5fc9d453b8c5dfa9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5fc9d453b8c5dfa9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5fc9d453b8c5dfa9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5fc9d453b8c5dfa9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5fc9d453b8c5dfa9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5fc9d453b8c5dfa9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5fc9d453b8c5dfa9)]
    fn rust_5fc9d453b8c5dfa9(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5fc9d453b8c5dfa9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5fc9d453b8c5dfa9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5FC9D453B8C5DFA9,
        GROUP_NAME,
        "count_rust_r_n_5fc9d453b8c5dfa9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5fc9d453b8c5dfa9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5fc9d453b8c5dfa9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5fc9d453b8c5dfa9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5fc9d453b8c5dfa9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5fc9d453b8c5dfa9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5fc9d453b8c5dfa9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5fc9d453b8c5dfa9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5fc9d453b8c5dfa9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5fc9d453b8c5dfa9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5fc9d453b8c5dfa9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5fc9d453b8c5dfa9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5fc9d453b8c5dfa9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5fc9d453b8c5dfa9)]
    fn reference_5fc9d453b8c5dfa9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5fc9d453b8c5dfa9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0e28ffc745063bd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0E28FFC745063BD0,
        GROUP_NAME,
        "count_rust_0_9a_f_0e28ffc745063bd0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0e28ffc745063bd0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0e28ffc745063bd0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0e28ffc745063bd0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0e28ffc745063bd0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0e28ffc745063bd0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0e28ffc745063bd0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0e28ffc745063bd0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0e28ffc745063bd0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0e28ffc745063bd0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0e28ffc745063bd0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0e28ffc745063bd0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0e28ffc745063bd0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0e28ffc745063bd0)]
    fn rust_0e28ffc745063bd0(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0e28ffc745063bd0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0e28ffc745063bd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0E28FFC745063BD0,
        GROUP_NAME,
        "count_rust_0_9a_f_0e28ffc745063bd0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0e28ffc745063bd0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0e28ffc745063bd0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0e28ffc745063bd0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0e28ffc745063bd0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0e28ffc745063bd0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0e28ffc745063bd0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0e28ffc745063bd0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0e28ffc745063bd0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0e28ffc745063bd0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0e28ffc745063bd0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0e28ffc745063bd0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0e28ffc745063bd0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0e28ffc745063bd0)]
    fn reference_0e28ffc745063bd0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0e28ffc745063bd0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2c5418273b3ef474(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2C5418273B3EF474, GROUP_NAME, "count_rust_0_9_2c5418273b3ef474")]
    #[bench::empty(args = (0usize), setup = setup_rust_2c5418273b3ef474)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2c5418273b3ef474)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2c5418273b3ef474)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2c5418273b3ef474)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2c5418273b3ef474)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2c5418273b3ef474)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2c5418273b3ef474)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2c5418273b3ef474)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2c5418273b3ef474)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2c5418273b3ef474)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2c5418273b3ef474)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2c5418273b3ef474)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2c5418273b3ef474)]
    fn rust_2c5418273b3ef474(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2c5418273b3ef474"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2c5418273b3ef474(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2C5418273B3EF474,
        GROUP_NAME,
        "count_rust_0_9_2c5418273b3ef474"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2c5418273b3ef474)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2c5418273b3ef474)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2c5418273b3ef474)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2c5418273b3ef474)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2c5418273b3ef474)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2c5418273b3ef474)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2c5418273b3ef474)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2c5418273b3ef474)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2c5418273b3ef474)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2c5418273b3ef474)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2c5418273b3ef474)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2c5418273b3ef474)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2c5418273b3ef474)]
    fn reference_2c5418273b3ef474(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2c5418273b3ef474"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b530ae0f7156859(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1B530AE0F7156859,
        GROUP_NAME,
        "count_rust_create_cron_owner_routine_1b530ae0f7156859"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1b530ae0f7156859)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b530ae0f7156859)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b530ae0f7156859)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b530ae0f7156859)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b530ae0f7156859)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b530ae0f7156859)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b530ae0f7156859)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b530ae0f7156859)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b530ae0f7156859)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b530ae0f7156859)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b530ae0f7156859)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b530ae0f7156859)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b530ae0f7156859)]
    fn rust_1b530ae0f7156859(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b530ae0f7156859"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b530ae0f7156859(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B530AE0F7156859,
        GROUP_NAME,
        "count_rust_create_cron_owner_routine_1b530ae0f7156859"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b530ae0f7156859)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b530ae0f7156859)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b530ae0f7156859)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b530ae0f7156859)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b530ae0f7156859)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b530ae0f7156859)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b530ae0f7156859)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b530ae0f7156859)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b530ae0f7156859)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b530ae0f7156859)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b530ae0f7156859)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b530ae0f7156859)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b530ae0f7156859)]
    fn reference_1b530ae0f7156859(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b530ae0f7156859"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_26de5ae0bfd32123(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_26DE5AE0BFD32123,
        GROUP_NAME,
        "count_rust_create_lightweight_owner_rou_26de5ae0bfd32123"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_26de5ae0bfd32123)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_26de5ae0bfd32123)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_26de5ae0bfd32123)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_26de5ae0bfd32123)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_26de5ae0bfd32123)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_26de5ae0bfd32123)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_26de5ae0bfd32123)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_26de5ae0bfd32123)]
    #[bench::space_run(args = (8usize), setup = setup_rust_26de5ae0bfd32123)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_26de5ae0bfd32123)]
    #[bench::alternating(args = (10usize), setup = setup_rust_26de5ae0bfd32123)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_26de5ae0bfd32123)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_26de5ae0bfd32123)]
    fn rust_26de5ae0bfd32123(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_26de5ae0bfd32123"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_26de5ae0bfd32123(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_26DE5AE0BFD32123,
        GROUP_NAME,
        "count_rust_create_lightweight_owner_rou_26de5ae0bfd32123"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_26de5ae0bfd32123)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_26de5ae0bfd32123)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_26de5ae0bfd32123)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_26de5ae0bfd32123)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_26de5ae0bfd32123)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_26de5ae0bfd32123)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_26de5ae0bfd32123)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_26de5ae0bfd32123)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_26de5ae0bfd32123)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_26de5ae0bfd32123)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_26de5ae0bfd32123)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_26de5ae0bfd32123)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_26de5ae0bfd32123)]
    fn reference_26de5ae0bfd32123(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_26de5ae0bfd32123"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_75ff96f5f25e18cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_75FF96F5F25E18CB,
        GROUP_NAME,
        "count_rust_create_failing_lightweight_o_75ff96f5f25e18cb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_75ff96f5f25e18cb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_75ff96f5f25e18cb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_75ff96f5f25e18cb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_75ff96f5f25e18cb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_75ff96f5f25e18cb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_75ff96f5f25e18cb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_75ff96f5f25e18cb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_75ff96f5f25e18cb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_75ff96f5f25e18cb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_75ff96f5f25e18cb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_75ff96f5f25e18cb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_75ff96f5f25e18cb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_75ff96f5f25e18cb)]
    fn rust_75ff96f5f25e18cb(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_75ff96f5f25e18cb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_75ff96f5f25e18cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_75FF96F5F25E18CB,
        GROUP_NAME,
        "count_rust_create_failing_lightweight_o_75ff96f5f25e18cb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_75ff96f5f25e18cb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_75ff96f5f25e18cb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_75ff96f5f25e18cb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_75ff96f5f25e18cb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_75ff96f5f25e18cb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_75ff96f5f25e18cb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_75ff96f5f25e18cb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_75ff96f5f25e18cb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_75ff96f5f25e18cb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_75ff96f5f25e18cb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_75ff96f5f25e18cb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_75ff96f5f25e18cb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_75ff96f5f25e18cb)]
    fn reference_75ff96f5f25e18cb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_75ff96f5f25e18cb"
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
                criterion::BenchmarkId::new(NATIVE_C8F2E6BB393E27A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c8f2e6bb393e27a3(regime);
                    bencher.iter(|| native_c8f2e6bb393e27a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C8F2E6BB393E27A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c8f2e6bb393e27a3(regime);
                    bencher.iter(|| rust_c8f2e6bb393e27a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C8F2E6BB393E27A3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c8f2e6bb393e27a3(regime);
                    bencher.iter(|| reference_c8f2e6bb393e27a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A919525E8AB4075A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a919525e8ab4075a(regime);
                    bencher.iter(|| native_a919525e8ab4075a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A919525E8AB4075A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a919525e8ab4075a(regime);
                    bencher.iter(|| rust_a919525e8ab4075a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A919525E8AB4075A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a919525e8ab4075a(regime);
                    bencher.iter(|| reference_a919525e8ab4075a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A36216B3C3B66B73.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a36216b3c3b66b73(regime);
                    bencher.iter(|| rust_a36216b3c3b66b73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A36216B3C3B66B73.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a36216b3c3b66b73(regime);
                    bencher.iter(|| reference_a36216b3c3b66b73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A15027D8B27EA352.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a15027d8b27ea352(regime);
                    bencher.iter(|| native_a15027d8b27ea352(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A15027D8B27EA352.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a15027d8b27ea352(regime);
                    bencher.iter(|| rust_a15027d8b27ea352(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A15027D8B27EA352.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a15027d8b27ea352(regime);
                    bencher.iter(|| reference_a15027d8b27ea352(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F9689F85D237B69E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f9689f85d237b69e(regime);
                    bencher.iter(|| rust_f9689f85d237b69e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F9689F85D237B69E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f9689f85d237b69e(regime);
                    bencher.iter(|| reference_f9689f85d237b69e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_20E8B27F515A7DB6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_20e8b27f515a7db6(regime);
                    bencher.iter(|| rust_20e8b27f515a7db6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_20E8B27F515A7DB6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_20e8b27f515a7db6(regime);
                    bencher.iter(|| reference_20e8b27f515a7db6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_60970E17799BBEFA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_60970e17799bbefa(regime);
                    bencher.iter(|| native_60970e17799bbefa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_60970E17799BBEFA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_60970e17799bbefa(regime);
                    bencher.iter(|| rust_60970e17799bbefa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_60970E17799BBEFA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_60970e17799bbefa(regime);
                    bencher.iter(|| reference_60970e17799bbefa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_438EBC4C0CC543B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_438ebc4c0cc543b0(regime);
                    bencher.iter(|| native_438ebc4c0cc543b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_438EBC4C0CC543B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_438ebc4c0cc543b0(regime);
                    bencher.iter(|| rust_438ebc4c0cc543b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_438EBC4C0CC543B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_438ebc4c0cc543b0(regime);
                    bencher.iter(|| reference_438ebc4c0cc543b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_05F4E1020E95A1E0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_05f4e1020e95a1e0(regime);
                    bencher.iter(|| native_05f4e1020e95a1e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_05F4E1020E95A1E0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_05f4e1020e95a1e0(regime);
                    bencher.iter(|| rust_05f4e1020e95a1e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_05F4E1020E95A1E0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_05f4e1020e95a1e0(regime);
                    bencher.iter(|| reference_05f4e1020e95a1e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C1B0814D6679CC88.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c1b0814d6679cc88(regime);
                    bencher.iter(|| native_c1b0814d6679cc88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C1B0814D6679CC88.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c1b0814d6679cc88(regime);
                    bencher.iter(|| rust_c1b0814d6679cc88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C1B0814D6679CC88.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c1b0814d6679cc88(regime);
                    bencher.iter(|| reference_c1b0814d6679cc88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1BEBBC94F23E695B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1bebbc94f23e695b(regime);
                    bencher.iter(|| rust_1bebbc94f23e695b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1BEBBC94F23E695B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1bebbc94f23e695b(regime);
                    bencher.iter(|| reference_1bebbc94f23e695b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8CBBEBC59EC35E49.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8cbbebc59ec35e49(regime);
                    bencher.iter(|| rust_8cbbebc59ec35e49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8CBBEBC59EC35E49.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8cbbebc59ec35e49(regime);
                    bencher.iter(|| reference_8cbbebc59ec35e49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A2EB6BD7576D4AFA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a2eb6bd7576d4afa(regime);
                    bencher.iter(|| native_a2eb6bd7576d4afa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A2EB6BD7576D4AFA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a2eb6bd7576d4afa(regime);
                    bencher.iter(|| rust_a2eb6bd7576d4afa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A2EB6BD7576D4AFA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a2eb6bd7576d4afa(regime);
                    bencher.iter(|| reference_a2eb6bd7576d4afa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3D484808CCEA48B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3d484808ccea48b2(regime);
                    bencher.iter(|| rust_3d484808ccea48b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3D484808CCEA48B2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3d484808ccea48b2(regime);
                    bencher.iter(|| reference_3d484808ccea48b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_26184CE3FADE9077.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_26184ce3fade9077(regime);
                    bencher.iter(|| rust_26184ce3fade9077(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_26184CE3FADE9077.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_26184ce3fade9077(regime);
                    bencher.iter(|| reference_26184ce3fade9077(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_81FBBD5AE9D0CCD7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_81fbbd5ae9d0ccd7(regime);
                    bencher.iter(|| rust_81fbbd5ae9d0ccd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_81FBBD5AE9D0CCD7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_81fbbd5ae9d0ccd7(regime);
                    bencher.iter(|| reference_81fbbd5ae9d0ccd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_87ED32ECDB1818CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_87ed32ecdb1818cd(regime);
                    bencher.iter(|| rust_87ed32ecdb1818cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_87ED32ECDB1818CD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_87ed32ecdb1818cd(regime);
                    bencher.iter(|| reference_87ed32ecdb1818cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF3188AC672988AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf3188ac672988ae(regime);
                    bencher.iter(|| rust_cf3188ac672988ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF3188AC672988AE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf3188ac672988ae(regime);
                    bencher.iter(|| reference_cf3188ac672988ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_10C00853836926DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_10c00853836926dc(regime);
                    bencher.iter(|| rust_10c00853836926dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_10C00853836926DC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_10c00853836926dc(regime);
                    bencher.iter(|| reference_10c00853836926dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E02F082D7B585DCD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e02f082d7b585dcd(regime);
                    bencher.iter(|| rust_e02f082d7b585dcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E02F082D7B585DCD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e02f082d7b585dcd(regime);
                    bencher.iter(|| reference_e02f082d7b585dcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09B5060A61609BC8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09b5060a61609bc8(regime);
                    bencher.iter(|| rust_09b5060a61609bc8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09B5060A61609BC8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09b5060a61609bc8(regime);
                    bencher.iter(|| reference_09b5060a61609bc8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2C00C433A2463DE7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2c00c433a2463de7(regime);
                    bencher.iter(|| rust_2c00c433a2463de7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2C00C433A2463DE7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2c00c433a2463de7(regime);
                    bencher.iter(|| reference_2c00c433a2463de7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7A60C621ABAC01A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7a60c621abac01a8(regime);
                    bencher.iter(|| rust_7a60c621abac01a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A60C621ABAC01A8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a60c621abac01a8(regime);
                    bencher.iter(|| reference_7a60c621abac01a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_53FFE9733F3AC50E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_53ffe9733f3ac50e(regime);
                    bencher.iter(|| rust_53ffe9733f3ac50e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_53FFE9733F3AC50E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_53ffe9733f3ac50e(regime);
                    bencher.iter(|| reference_53ffe9733f3ac50e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_61A5595902842EF0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_61a5595902842ef0(regime);
                    bencher.iter(|| rust_61a5595902842ef0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_61A5595902842EF0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_61a5595902842ef0(regime);
                    bencher.iter(|| reference_61a5595902842ef0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E758DB62FB85F47B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e758db62fb85f47b(regime);
                    bencher.iter(|| rust_e758db62fb85f47b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E758DB62FB85F47B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e758db62fb85f47b(regime);
                    bencher.iter(|| reference_e758db62fb85f47b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5FC9D453B8C5DFA9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5fc9d453b8c5dfa9(regime);
                    bencher.iter(|| rust_5fc9d453b8c5dfa9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5FC9D453B8C5DFA9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5fc9d453b8c5dfa9(regime);
                    bencher.iter(|| reference_5fc9d453b8c5dfa9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0E28FFC745063BD0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0e28ffc745063bd0(regime);
                    bencher.iter(|| rust_0e28ffc745063bd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0E28FFC745063BD0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0e28ffc745063bd0(regime);
                    bencher.iter(|| reference_0e28ffc745063bd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2C5418273B3EF474.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2c5418273b3ef474(regime);
                    bencher.iter(|| rust_2c5418273b3ef474(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2C5418273B3EF474.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2c5418273b3ef474(regime);
                    bencher.iter(|| reference_2c5418273b3ef474(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B530AE0F7156859.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b530ae0f7156859(regime);
                    bencher.iter(|| rust_1b530ae0f7156859(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B530AE0F7156859.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b530ae0f7156859(regime);
                    bencher.iter(|| reference_1b530ae0f7156859(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_26DE5AE0BFD32123.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_26de5ae0bfd32123(regime);
                    bencher.iter(|| rust_26de5ae0bfd32123(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_26DE5AE0BFD32123.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_26de5ae0bfd32123(regime);
                    bencher.iter(|| reference_26de5ae0bfd32123(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_75FF96F5F25E18CB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_75ff96f5f25e18cb(regime);
                    bencher.iter(|| rust_75ff96f5f25e18cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_75FF96F5F25E18CB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_75ff96f5f25e18cb(regime);
                    bencher.iter(|| reference_75ff96f5f25e18cb(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_C8F2E6BB393E27A3 , RUST_C8F2E6BB393E27A3 , REFERENCE_C8F2E6BB393E27A3 , NATIVE_A919525E8AB4075A , RUST_A919525E8AB4075A , REFERENCE_A919525E8AB4075A , RUST_A36216B3C3B66B73 , REFERENCE_A36216B3C3B66B73 , NATIVE_A15027D8B27EA352 , RUST_A15027D8B27EA352 , REFERENCE_A15027D8B27EA352 , RUST_F9689F85D237B69E , REFERENCE_F9689F85D237B69E , RUST_20E8B27F515A7DB6 , REFERENCE_20E8B27F515A7DB6 , NATIVE_60970E17799BBEFA , RUST_60970E17799BBEFA , REFERENCE_60970E17799BBEFA , NATIVE_438EBC4C0CC543B0 , RUST_438EBC4C0CC543B0 , REFERENCE_438EBC4C0CC543B0 , NATIVE_05F4E1020E95A1E0 , RUST_05F4E1020E95A1E0 , REFERENCE_05F4E1020E95A1E0 , NATIVE_C1B0814D6679CC88 , RUST_C1B0814D6679CC88 , REFERENCE_C1B0814D6679CC88 , RUST_1BEBBC94F23E695B , REFERENCE_1BEBBC94F23E695B , RUST_8CBBEBC59EC35E49 , REFERENCE_8CBBEBC59EC35E49 , NATIVE_A2EB6BD7576D4AFA , RUST_A2EB6BD7576D4AFA , REFERENCE_A2EB6BD7576D4AFA , RUST_3D484808CCEA48B2 , REFERENCE_3D484808CCEA48B2 , RUST_26184CE3FADE9077 , REFERENCE_26184CE3FADE9077 , RUST_81FBBD5AE9D0CCD7 , REFERENCE_81FBBD5AE9D0CCD7 , RUST_87ED32ECDB1818CD , REFERENCE_87ED32ECDB1818CD , RUST_CF3188AC672988AE , REFERENCE_CF3188AC672988AE , RUST_10C00853836926DC , REFERENCE_10C00853836926DC , RUST_E02F082D7B585DCD , REFERENCE_E02F082D7B585DCD , RUST_09B5060A61609BC8 , REFERENCE_09B5060A61609BC8 , RUST_2C00C433A2463DE7 , REFERENCE_2C00C433A2463DE7 , RUST_7A60C621ABAC01A8 , REFERENCE_7A60C621ABAC01A8 , RUST_53FFE9733F3AC50E , REFERENCE_53FFE9733F3AC50E , RUST_61A5595902842EF0 , REFERENCE_61A5595902842EF0 , RUST_E758DB62FB85F47B , REFERENCE_E758DB62FB85F47B , RUST_5FC9D453B8C5DFA9 , REFERENCE_5FC9D453B8C5DFA9 , RUST_0E28FFC745063BD0 , REFERENCE_0E28FFC745063BD0 , RUST_2C5418273B3EF474 , REFERENCE_2C5418273B3EF474 , RUST_1B530AE0F7156859 , REFERENCE_1B530AE0F7156859 , RUST_26DE5AE0BFD32123 , REFERENCE_26DE5AE0BFD32123 , RUST_75FF96F5F25E18CB , REFERENCE_75FF96F5F25E18CB] , } , } ,);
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
