//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_nested_repeat_ascii_000";
regexity::regex!(Native0, "([0-9]++\\.[0-9]+)", dialect = Python);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "([0-9]++\\.[0-9]+)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "([a-z0-9_]+([.-][a-z_][a-z0-9_]*)*)-([a-z0-9_.+-]+)",
    dialect = Python
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "([a-z0-9_]+([.-][a-z_][a-z0-9_]*)*)-([a-z0-9_.+-]+)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "([0-9]+(?:\\.[0-9]+)?)ns", dialect = Python);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "([0-9]+(?:\\.[0-9]+)?)ns", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "(?P<backslashes>\\\\+)(?P<body>(u(?P<u>[a-fA-F0-9]{4}))|(U(?P<U>[a-fA-F0-9]{8}))|(x(?P<x>[a-fA-F0-9]{2}))|(N\\{(?P<N>[a-zA-Z0-9 \\-]{2,})\\}))?",
    dialect = Python
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "(?P<backslashes>\\\\+)(?P<body>(u(?P<u>[a-fA-F0-9]{4}))|(U(?P<U>[a-fA-F0-9]{8}))|(x(?P<x>[a-fA-F0-9]{2}))|(N\\{(?P<N>[a-zA-Z0-9 \\-]{2,})\\}))?",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "(?P<order1>[<>|=]?)(?P<repeats> *[(]?[ ,0-9]*[)]? *)(?P<order2>[<>|=]?)(?P<dtype>[A-Za-z0-9.?]*(?:\\[[a-zA-Z0-9,.]+\\])?)",
    dialect = Python
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "(?P<order1>[<>|=]?)(?P<repeats> *[(]?[ ,0-9]*[)]? *)(?P<order2>[<>|=]?)(?P<dtype>[A-Za-z0-9.?]*(?:\\[[a-zA-Z0-9,.]+\\])?)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "[1-9][0-9]*(\\'[0-9]+)*", dialect = Python);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "[1-9][0-9]*(\\'[0-9]+)*", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "[a-z0-9]+(?:[._-][a-z0-9]+)*", dialect = Python);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "[a-z0-9]+(?:[._-][a-z0-9]+)*", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "[a-z0-9]+(?:-[a-z0-9]+)*", dialect = Python);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "[a-z0-9]+(?:-[a-z0-9]+)*", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "[0-9]+(?:\\.[0-9]+)?", dialect = Python);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "[0-9]+(?:\\.[0-9]+)?", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "[0-9]++(st|nd|rd|th)", dialect = Python);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "[0-9]++(st|nd|rd|th)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "(?i)([0-9a-f]{2}:){5}[0-9a-f]{2}",
    dialect = Python
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "(?i)([0-9a-f]{2}:){5}[0-9a-f]{2}", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "([a-z]+:)?//", dialect = Python);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "([a-z]+:)?//", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "-?[0-9]+(\\.[0-9]+)?", dialect = Python);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "-?[0-9]+(\\.[0-9]+)?", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "(?x)\n        V\n        (?P<original_voice>O?)\n        (?P<vlang>[FA]|E\\[[A-Z]+\\]|EU)?\n        (?P<audio_desc>AUD|)\n        (?:\n            (?P<has_sub>-ST)\n            (?P<sdh_sub>M?)\n            (?P<sub_lang>[FA]|E\\[[A-Z]+\\]|EU)\n        )?\n    ",
    dialect = Python
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "(?x)\n        V\n        (?P<original_voice>O?)\n        (?P<vlang>[FA]|E\\[[A-Z]+\\]|EU)?\n        (?P<audio_desc>AUD|)\n        (?:\n            (?P<has_sub>-ST)\n            (?P<sdh_sub>M?)\n            (?P<sub_lang>[FA]|E\\[[A-Z]+\\]|EU)\n        )?\n    ",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "0[xX][0-9a-fA-F]+(\\'[0-9a-fA-F]+)*",
    dialect = Python
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "0[xX][0-9a-fA-F]+(\\'[0-9a-fA-F]+)*",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "0[bB][01]+(\\'[01]+)*", dialect = Python);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "0[bB][01]+(\\'[01]+)*", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "\\+[a-z0-9]+(?:[-_\\.][a-z0-9]+)*",
    dialect = Python
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "\\+[a-z0-9]+(?:[-_\\.][a-z0-9]+)*", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "0[0-7]*(\\'[0-7]+)*", dialect = Python);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "0[0-7]*(\\'[0-7]+)*", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "&[ \\t]*\\n(?:[ \\t]*&)?", dialect = Python);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "&[ \\t]*\\n(?:[ \\t]*&)?", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "sqlalchemy/([a-z_]+/){0,2}[a-z_]+\\.py",
    dialect = Python
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "sqlalchemy/([a-z_]+/){0,2}[a-z_]+\\.py",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "\n    [+-]?(\n    # decimal\n      ([0-9]+(\\'[0-9]+)*[eE][+-]?[0-9]+(\\'[0-9]+)*)\n    | (([0-9]+(\\'[0-9]+)*)?\\.[0-9]+(\\'[0-9]+)*([eE][+-]?[0-9]+(\\'[0-9]+)*)?)\n    | ([0-9]+(\\'[0-9]+)*\\.([eE][+-]?[0-9]+(\\'[0-9]+)*)?)\n    # hex\n    | (0[xX][0-9a-fA-F]+(\\'[0-9a-fA-F]+)*[pP][+-]?[0-9a-fA-F]+(\\'[0-9a-fA-F]+)*)\n    | (0[xX]([0-9a-fA-F]+(\\'[0-9a-fA-F]+)*)?\\.\n        [0-9a-fA-F]+(\\'[0-9a-fA-F]+)*([pP][+-]?[0-9a-fA-F]+(\\'[0-9a-fA-F]+)*)?)\n    | (0[xX][0-9a-fA-F]+(\\'[0-9a-fA-F]+)*\\.([pP][+-]?[0-9a-fA-F]+(\\'[0-9a-fA-F]+)*)?)\n    )\n    ",
    dialect = Python
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "\n    [+-]?(\n    # decimal\n      ([0-9]+(\\'[0-9]+)*[eE][+-]?[0-9]+(\\'[0-9]+)*)\n    | (([0-9]+(\\'[0-9]+)*)?\\.[0-9]+(\\'[0-9]+)*([eE][+-]?[0-9]+(\\'[0-9]+)*)?)\n    | ([0-9]+(\\'[0-9]+)*\\.([eE][+-]?[0-9]+(\\'[0-9]+)*)?)\n    # hex\n    | (0[xX][0-9a-fA-F]+(\\'[0-9a-fA-F]+)*[pP][+-]?[0-9a-fA-F]+(\\'[0-9a-fA-F]+)*)\n    | (0[xX]([0-9a-fA-F]+(\\'[0-9a-fA-F]+)*)?\\.\n        [0-9a-fA-F]+(\\'[0-9a-fA-F]+)*([pP][+-]?[0-9a-fA-F]+(\\'[0-9a-fA-F]+)*)?)\n    | (0[xX][0-9a-fA-F]+(\\'[0-9a-fA-F]+)*\\.([pP][+-]?[0-9a-fA-F]+(\\'[0-9a-fA-F]+)*)?)\n    )\n    ",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "\nhttps?://                   # http:// or https://\n(?:w{3}\\.)?                 # www-dot\n[a-zA-z0-9_-]+              # domain name\n\\.                          # dot\n[a-zA-Z0-9_-]+              # extension\n",
    dialect = Python
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "\nhttps?://                   # http:// or https://\n(?:w{3}\\.)?                 # www-dot\n[a-zA-z0-9_-]+              # domain name\n\\.                          # dot\n[a-zA-Z0-9_-]+              # extension\n",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "([a-zA-Z][a-zA-Z0-9+.-]*)?", dialect = Python);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "([a-zA-Z][a-zA-Z0-9+.-]*)?", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "\n0\n(?:\n    x[0-9A-Fa-f](?:_?[0-9A-Fa-f])*   # hex\n    |\n    b[01](?:_?[01])*                 # bin\n    |\n    o[0-7](?:_?[0-7])*               # oct\n)\n|\n[+-]?(?:0|[1-9](?:_?[0-9])*)         # dec, integer part\n(?P<floatpart>\n    (?:\\.[0-9](?:_?[0-9])*)?         # optional fractional part\n    (?:[eE][+-]?[0-9](?:_?[0-9])*)?  # optional exponent part\n)\n",
    dialect = Python
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "\n0\n(?:\n    x[0-9A-Fa-f](?:_?[0-9A-Fa-f])*   # hex\n    |\n    b[01](?:_?[01])*                 # bin\n    |\n    o[0-7](?:_?[0-7])*               # oct\n)\n|\n[+-]?(?:0|[1-9](?:_?[0-9])*)         # dec, integer part\n(?P<floatpart>\n    (?:\\.[0-9](?:_?[0-9])*)?         # optional fractional part\n    (?:[eE][+-]?[0-9](?:_?[0-9])*)?  # optional exponent part\n)\n",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
static ENTRIES: [support::Entry; 24usize] = [
    support::Entry {
        local: 0usize,
        index: 2329usize,
        id: "7ef1db9bc783cc5f",
        pattern: "([0-9]++\\.[0-9]+)",
        engine: "Python regex",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/models/clvp/number_normalizer.py#L211",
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
        index: 2546usize,
        id: "915bcd9ffe7ef814",
        pattern: "([a-z0-9_]+([.-][a-z_][a-z0-9_]*)*)-([a-z0-9_.+-]+)",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/distlib/util.py#L851",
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
        index: 15380usize,
        id: "6f92d757e1865fdc",
        pattern: "([0-9]+(?:\\.[0-9]+)?)ns",
        engine: "Python re",
        url: "https://github.com/cscad906/PVT-corner-slack-prediction-/blob/08074058555bb05da761e00e9cc75e6f32a8685a/spice/pt_spice_deck/py/retarget_corner_deck.py#L16",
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
        index: 1391usize,
        id: "60fabcc967a551f4",
        pattern: "(?P<backslashes>\\\\+)(?P<body>(u(?P<u>[a-fA-F0-9]{4}))|(U(?P<U>[a-fA-F0-9]{8}))|(x(?P<x>[a-fA-F0-9]{2}))|(N\\{(?P<N>[a-zA-Z0-9 \\-]{2,})\\}))?",
        engine: "Python re",
        url: "https://github.com/psf/black/blob/8947c48ef2077c3a301b03c1e814dc2e3f78436e/src/black/strings.py#L18",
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
        index: 1410usize,
        id: "764c9926f0161622",
        pattern: "(?P<order1>[<>|=]?)(?P<repeats> *[(]?[ ,0-9]*[)]? *)(?P<order2>[<>|=]?)(?P<dtype>[A-Za-z0-9.?]*(?:\\[[a-zA-Z0-9,.]+\\])?)",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/_core/_internal.py#L141",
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
        index: 5521usize,
        id: "3eb2fb9606cdb74b",
        pattern: "[1-9][0-9]*(\\'[0-9]+)*",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/util/cfamily.py#L39",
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
        index: 6136usize,
        id: "e42ef9bf1c8174d5",
        pattern: "[a-z0-9]+(?:[._-][a-z0-9]+)*",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/packaging/version.py#L258",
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
        index: 6135usize,
        id: "1c3fbf6dc16a7a70",
        pattern: "[a-z0-9]+(?:-[a-z0-9]+)*",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/packaging/utils.py#L74",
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
        index: 5492usize,
        id: "4bf9c1a262d01a72",
        pattern: "[0-9]+(?:\\.[0-9]+)?",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/cookies.py#L1372",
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
        index: 5493usize,
        id: "f70dea479efbdd2b",
        pattern: "[0-9]++(st|nd|rd|th)",
        engine: "Python regex",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/models/clvp/number_normalizer.py#L212",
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
        index: 15566usize,
        id: "f033f701137f2ca2",
        pattern: "(?i)([0-9a-f]{2}:){5}[0-9a-f]{2}",
        engine: "Python re",
        url: "https://github.com/niallsmart/dhb-ax-buildroot/blob/d1a5d1d36e361bfe6a5312c8c38c22ab50835a2a/tools/dvr_config.py#L17",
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
        index: 2568usize,
        id: "046dd406d0f30984",
        pattern: "([a-z]+:)?//",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/builders/linkcheck.py#L64",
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
        index: 3355usize,
        id: "7bff4a1665dba1f7",
        pattern: "-?[0-9]+(\\.[0-9]+)?",
        engine: "Python re",
        url: "https://github.com/pallets/werkzeug/blob/0005c79e09bae5f4cc2bd8ccd468d7dafe24a455/src/werkzeug/datastructures/accept.py#L16",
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
        index: 1760usize,
        id: "b709eacc217fda0b",
        pattern: "(?x)\n        V\n        (?P<original_voice>O?)\n        (?P<vlang>[FA]|E\\[[A-Z]+\\]|EU)?\n        (?P<audio_desc>AUD|)\n        (?:\n            (?P<has_sub>-ST)\n            (?P<sdh_sub>M?)\n            (?P<sub_lang>[FA]|E\\[[A-Z]+\\]|EU)\n        )?\n    ",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/arte.py#L96",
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
        index: 3686usize,
        id: "4ef572e6d00e60a1",
        pattern: "0[xX][0-9a-fA-F]+(\\'[0-9a-fA-F]+)*",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/util/cfamily.py#L41",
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
        index: 3685usize,
        id: "f59bad702debeee9",
        pattern: "0[bB][01]+(\\'[01]+)*",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/util/cfamily.py#L42",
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
        index: 6578usize,
        id: "6ee92069384c99d2",
        pattern: "\\+[a-z0-9]+(?:[-_\\.][a-z0-9]+)*",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/packaging/_tokenizer.py#L90",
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
        index: 3684usize,
        id: "a8fd7f2105f3f418",
        pattern: "0[0-7]*(\\'[0-7]+)*",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/util/cfamily.py#L40",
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
        index: 15034usize,
        id: "f49fbd7b584ed3b6",
        pattern: "&[ \\t]*\\n(?:[ \\t]*&)?",
        engine: "Python re",
        url: "https://github.com/aradi/fypp/blob/fc255be56ee2b0ad5833ecb567a477db2cc61167/src/fypp.py#L133",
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
        index: 13759usize,
        id: "2bfdf458e64ea106",
        pattern: "sqlalchemy/([a-z_]+/){0,2}[a-z_]+\\.py",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/util/langhelpers.py#L2016",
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
        index: 52usize,
        id: "a4c846798ac986dd",
        pattern: "\n    [+-]?(\n    # decimal\n      ([0-9]+(\\'[0-9]+)*[eE][+-]?[0-9]+(\\'[0-9]+)*)\n    | (([0-9]+(\\'[0-9]+)*)?\\.[0-9]+(\\'[0-9]+)*([eE][+-]?[0-9]+(\\'[0-9]+)*)?)\n    | ([0-9]+(\\'[0-9]+)*\\.([eE][+-]?[0-9]+(\\'[0-9]+)*)?)\n    # hex\n    | (0[xX][0-9a-fA-F]+(\\'[0-9a-fA-F]+)*[pP][+-]?[0-9a-fA-F]+(\\'[0-9a-fA-F]+)*)\n    | (0[xX]([0-9a-fA-F]+(\\'[0-9a-fA-F]+)*)?\\.\n        [0-9a-fA-F]+(\\'[0-9a-fA-F]+)*([pP][+-]?[0-9a-fA-F]+(\\'[0-9a-fA-F]+)*)?)\n    | (0[xX][0-9a-fA-F]+(\\'[0-9a-fA-F]+)*\\.([pP][+-]?[0-9a-fA-F]+(\\'[0-9a-fA-F]+)*)?)\n    )\n    ",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/util/cfamily.py#L56",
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
        index: 15106usize,
        id: "b739a8fcf663a2ff",
        pattern: "\nhttps?://                   # http:// or https://\n(?:w{3}\\.)?                 # www-dot\n[a-zA-z0-9_-]+              # domain name\n\\.                          # dot\n[a-zA-Z0-9_-]+              # extension\n",
        engine: "Python re",
        url: "https://github.com/shampadsharkar/pytictactoe/blob/09ad8f8d6643c36b3b45dd45bc3730bbfdf6b7f0/urlExtractor.py#L6",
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
        index: 2556usize,
        id: "43913e2fe76ccebd",
        pattern: "([a-zA-Z][a-zA-Z0-9+.-]*)?",
        engine: "Python re",
        url: "https://github.com/encode/httpx/blob/b5addb64f0161ff6bfe94c124ef76f6a1fba5254/httpx/_urlparse.py#L141",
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
        index: 15171usize,
        id: "6f71a30d633e6397",
        pattern: "\n0\n(?:\n    x[0-9A-Fa-f](?:_?[0-9A-Fa-f])*   # hex\n    |\n    b[01](?:_?[01])*                 # bin\n    |\n    o[0-7](?:_?[0-7])*               # oct\n)\n|\n[+-]?(?:0|[1-9](?:_?[0-9])*)         # dec, integer part\n(?P<floatpart>\n    (?:\\.[0-9](?:_?[0-9])*)?         # optional fractional part\n    (?:[eE][+-]?[0-9](?:_?[0-9])*)?  # optional exponent part\n)\n",
        engine: "Python re",
        url: "https://github.com/beak00hyunmin7/coding/blob/ce1cbffbc856de958308fd32ee13bee7ae292425/sejong_yucheital_project/project_yucheital/yuche_backend/venv/Lib/site-packages/setuptools/_vendor/tomli/_re.py#L19",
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
];
mod measurements {
    use super::*;
    fn setup_native_7ef1db9bc783cc5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7EF1DB9BC783CC5F,
        GROUP_NAME,
        "count_python_0_9_0_9_7ef1db9bc783cc5f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7ef1db9bc783cc5f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7ef1db9bc783cc5f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7ef1db9bc783cc5f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7ef1db9bc783cc5f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7ef1db9bc783cc5f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7ef1db9bc783cc5f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7ef1db9bc783cc5f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7ef1db9bc783cc5f)]
    #[bench::space_run(args = (8usize), setup = setup_native_7ef1db9bc783cc5f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7ef1db9bc783cc5f)]
    #[bench::alternating(args = (10usize), setup = setup_native_7ef1db9bc783cc5f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7ef1db9bc783cc5f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7ef1db9bc783cc5f)]
    fn native_7ef1db9bc783cc5f(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7ef1db9bc783cc5f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7ef1db9bc783cc5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7EF1DB9BC783CC5F,
        GROUP_NAME,
        "count_rust_0_9_0_9_7ef1db9bc783cc5f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7ef1db9bc783cc5f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7ef1db9bc783cc5f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7ef1db9bc783cc5f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7ef1db9bc783cc5f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7ef1db9bc783cc5f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7ef1db9bc783cc5f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7ef1db9bc783cc5f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7ef1db9bc783cc5f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7ef1db9bc783cc5f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7ef1db9bc783cc5f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7ef1db9bc783cc5f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7ef1db9bc783cc5f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7ef1db9bc783cc5f)]
    fn rust_7ef1db9bc783cc5f(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7ef1db9bc783cc5f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7ef1db9bc783cc5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7EF1DB9BC783CC5F,
        GROUP_NAME,
        "count_rust_0_9_0_9_7ef1db9bc783cc5f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7ef1db9bc783cc5f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7ef1db9bc783cc5f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7ef1db9bc783cc5f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7ef1db9bc783cc5f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7ef1db9bc783cc5f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7ef1db9bc783cc5f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7ef1db9bc783cc5f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7ef1db9bc783cc5f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7ef1db9bc783cc5f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7ef1db9bc783cc5f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7ef1db9bc783cc5f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7ef1db9bc783cc5f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7ef1db9bc783cc5f)]
    fn reference_7ef1db9bc783cc5f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7ef1db9bc783cc5f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_915bcd9ffe7ef814(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_915BCD9FFE7EF814,
        GROUP_NAME,
        "count_python_a_z0_9_a_915bcd9ffe7ef814"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_915bcd9ffe7ef814)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_915bcd9ffe7ef814)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_915bcd9ffe7ef814)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_915bcd9ffe7ef814)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_915bcd9ffe7ef814)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_915bcd9ffe7ef814)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_915bcd9ffe7ef814)]
    #[bench::zero_run(args = (7usize), setup = setup_native_915bcd9ffe7ef814)]
    #[bench::space_run(args = (8usize), setup = setup_native_915bcd9ffe7ef814)]
    #[bench::newline_run(args = (9usize), setup = setup_native_915bcd9ffe7ef814)]
    #[bench::alternating(args = (10usize), setup = setup_native_915bcd9ffe7ef814)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_915bcd9ffe7ef814)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_915bcd9ffe7ef814)]
    fn native_915bcd9ffe7ef814(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_915bcd9ffe7ef814"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_915bcd9ffe7ef814(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_915BCD9FFE7EF814,
        GROUP_NAME,
        "count_rust_a_z0_9_a_915bcd9ffe7ef814"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_915bcd9ffe7ef814)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_915bcd9ffe7ef814)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_915bcd9ffe7ef814)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_915bcd9ffe7ef814)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_915bcd9ffe7ef814)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_915bcd9ffe7ef814)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_915bcd9ffe7ef814)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_915bcd9ffe7ef814)]
    #[bench::space_run(args = (8usize), setup = setup_rust_915bcd9ffe7ef814)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_915bcd9ffe7ef814)]
    #[bench::alternating(args = (10usize), setup = setup_rust_915bcd9ffe7ef814)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_915bcd9ffe7ef814)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_915bcd9ffe7ef814)]
    fn rust_915bcd9ffe7ef814(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_915bcd9ffe7ef814"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_915bcd9ffe7ef814(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_915BCD9FFE7EF814,
        GROUP_NAME,
        "count_rust_a_z0_9_a_915bcd9ffe7ef814"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_915bcd9ffe7ef814)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_915bcd9ffe7ef814)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_915bcd9ffe7ef814)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_915bcd9ffe7ef814)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_915bcd9ffe7ef814)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_915bcd9ffe7ef814)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_915bcd9ffe7ef814)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_915bcd9ffe7ef814)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_915bcd9ffe7ef814)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_915bcd9ffe7ef814)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_915bcd9ffe7ef814)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_915bcd9ffe7ef814)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_915bcd9ffe7ef814)]
    fn reference_915bcd9ffe7ef814(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_915bcd9ffe7ef814"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6f92d757e1865fdc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6F92D757E1865FDC,
        GROUP_NAME,
        "count_rust_0_9_0_9_6f92d757e1865fdc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6f92d757e1865fdc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6f92d757e1865fdc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6f92d757e1865fdc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6f92d757e1865fdc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6f92d757e1865fdc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6f92d757e1865fdc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6f92d757e1865fdc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6f92d757e1865fdc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6f92d757e1865fdc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6f92d757e1865fdc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6f92d757e1865fdc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6f92d757e1865fdc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6f92d757e1865fdc)]
    fn rust_6f92d757e1865fdc(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6f92d757e1865fdc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6f92d757e1865fdc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6F92D757E1865FDC,
        GROUP_NAME,
        "count_rust_0_9_0_9_6f92d757e1865fdc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6f92d757e1865fdc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6f92d757e1865fdc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6f92d757e1865fdc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6f92d757e1865fdc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6f92d757e1865fdc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6f92d757e1865fdc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6f92d757e1865fdc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6f92d757e1865fdc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6f92d757e1865fdc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6f92d757e1865fdc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6f92d757e1865fdc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6f92d757e1865fdc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6f92d757e1865fdc)]
    fn reference_6f92d757e1865fdc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6f92d757e1865fdc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_60fabcc967a551f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_60FABCC967A551F4,
        GROUP_NAME,
        "count_rust_p_backslashes_p_body_60fabcc967a551f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_60fabcc967a551f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_60fabcc967a551f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_60fabcc967a551f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_60fabcc967a551f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_60fabcc967a551f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_60fabcc967a551f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_60fabcc967a551f4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_60fabcc967a551f4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_60fabcc967a551f4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_60fabcc967a551f4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_60fabcc967a551f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_60fabcc967a551f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_60fabcc967a551f4)]
    fn rust_60fabcc967a551f4(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_60fabcc967a551f4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_60fabcc967a551f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_60FABCC967A551F4,
        GROUP_NAME,
        "count_rust_p_backslashes_p_body_60fabcc967a551f4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_60fabcc967a551f4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_60fabcc967a551f4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_60fabcc967a551f4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_60fabcc967a551f4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_60fabcc967a551f4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_60fabcc967a551f4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_60fabcc967a551f4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_60fabcc967a551f4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_60fabcc967a551f4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_60fabcc967a551f4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_60fabcc967a551f4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_60fabcc967a551f4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_60fabcc967a551f4)]
    fn reference_60fabcc967a551f4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_60fabcc967a551f4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_764c9926f0161622(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_764C9926F0161622,
        GROUP_NAME,
        "count_python_p_order1_p_repeats_764c9926f0161622"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_764c9926f0161622)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_764c9926f0161622)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_764c9926f0161622)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_764c9926f0161622)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_764c9926f0161622)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_764c9926f0161622)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_764c9926f0161622)]
    #[bench::zero_run(args = (7usize), setup = setup_native_764c9926f0161622)]
    #[bench::space_run(args = (8usize), setup = setup_native_764c9926f0161622)]
    #[bench::newline_run(args = (9usize), setup = setup_native_764c9926f0161622)]
    #[bench::alternating(args = (10usize), setup = setup_native_764c9926f0161622)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_764c9926f0161622)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_764c9926f0161622)]
    fn native_764c9926f0161622(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_764c9926f0161622"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_764c9926f0161622(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_764C9926F0161622,
        GROUP_NAME,
        "count_rust_p_order1_p_repeats_764c9926f0161622"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_764c9926f0161622)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_764c9926f0161622)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_764c9926f0161622)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_764c9926f0161622)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_764c9926f0161622)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_764c9926f0161622)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_764c9926f0161622)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_764c9926f0161622)]
    #[bench::space_run(args = (8usize), setup = setup_rust_764c9926f0161622)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_764c9926f0161622)]
    #[bench::alternating(args = (10usize), setup = setup_rust_764c9926f0161622)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_764c9926f0161622)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_764c9926f0161622)]
    fn rust_764c9926f0161622(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_764c9926f0161622"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_764c9926f0161622(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_764C9926F0161622,
        GROUP_NAME,
        "count_rust_p_order1_p_repeats_764c9926f0161622"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_764c9926f0161622)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_764c9926f0161622)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_764c9926f0161622)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_764c9926f0161622)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_764c9926f0161622)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_764c9926f0161622)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_764c9926f0161622)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_764c9926f0161622)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_764c9926f0161622)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_764c9926f0161622)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_764c9926f0161622)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_764c9926f0161622)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_764c9926f0161622)]
    fn reference_764c9926f0161622(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_764c9926f0161622"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3eb2fb9606cdb74b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3EB2FB9606CDB74B,
        GROUP_NAME,
        "count_python_1_9_0_9_3eb2fb9606cdb74b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3eb2fb9606cdb74b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3eb2fb9606cdb74b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3eb2fb9606cdb74b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3eb2fb9606cdb74b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3eb2fb9606cdb74b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3eb2fb9606cdb74b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3eb2fb9606cdb74b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3eb2fb9606cdb74b)]
    #[bench::space_run(args = (8usize), setup = setup_native_3eb2fb9606cdb74b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3eb2fb9606cdb74b)]
    #[bench::alternating(args = (10usize), setup = setup_native_3eb2fb9606cdb74b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3eb2fb9606cdb74b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3eb2fb9606cdb74b)]
    fn native_3eb2fb9606cdb74b(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3eb2fb9606cdb74b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3eb2fb9606cdb74b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3EB2FB9606CDB74B,
        GROUP_NAME,
        "count_rust_1_9_0_9_3eb2fb9606cdb74b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3eb2fb9606cdb74b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3eb2fb9606cdb74b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3eb2fb9606cdb74b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3eb2fb9606cdb74b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3eb2fb9606cdb74b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3eb2fb9606cdb74b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3eb2fb9606cdb74b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3eb2fb9606cdb74b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3eb2fb9606cdb74b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3eb2fb9606cdb74b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3eb2fb9606cdb74b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3eb2fb9606cdb74b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3eb2fb9606cdb74b)]
    fn rust_3eb2fb9606cdb74b(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3eb2fb9606cdb74b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3eb2fb9606cdb74b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3EB2FB9606CDB74B,
        GROUP_NAME,
        "count_rust_1_9_0_9_3eb2fb9606cdb74b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3eb2fb9606cdb74b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3eb2fb9606cdb74b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3eb2fb9606cdb74b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3eb2fb9606cdb74b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3eb2fb9606cdb74b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3eb2fb9606cdb74b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3eb2fb9606cdb74b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3eb2fb9606cdb74b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3eb2fb9606cdb74b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3eb2fb9606cdb74b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3eb2fb9606cdb74b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3eb2fb9606cdb74b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3eb2fb9606cdb74b)]
    fn reference_3eb2fb9606cdb74b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3eb2fb9606cdb74b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e42ef9bf1c8174d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E42EF9BF1C8174D5,
        GROUP_NAME,
        "count_rust_a_z0_9_a_e42ef9bf1c8174d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e42ef9bf1c8174d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e42ef9bf1c8174d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e42ef9bf1c8174d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e42ef9bf1c8174d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e42ef9bf1c8174d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e42ef9bf1c8174d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e42ef9bf1c8174d5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e42ef9bf1c8174d5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e42ef9bf1c8174d5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e42ef9bf1c8174d5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e42ef9bf1c8174d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e42ef9bf1c8174d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e42ef9bf1c8174d5)]
    fn rust_e42ef9bf1c8174d5(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e42ef9bf1c8174d5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e42ef9bf1c8174d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E42EF9BF1C8174D5,
        GROUP_NAME,
        "count_rust_a_z0_9_a_e42ef9bf1c8174d5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e42ef9bf1c8174d5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e42ef9bf1c8174d5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e42ef9bf1c8174d5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e42ef9bf1c8174d5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e42ef9bf1c8174d5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e42ef9bf1c8174d5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e42ef9bf1c8174d5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e42ef9bf1c8174d5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e42ef9bf1c8174d5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e42ef9bf1c8174d5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e42ef9bf1c8174d5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e42ef9bf1c8174d5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e42ef9bf1c8174d5)]
    fn reference_e42ef9bf1c8174d5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e42ef9bf1c8174d5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1c3fbf6dc16a7a70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1C3FBF6DC16A7A70,
        GROUP_NAME,
        "count_rust_a_z0_9_a_1c3fbf6dc16a7a70"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1c3fbf6dc16a7a70)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1c3fbf6dc16a7a70)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1c3fbf6dc16a7a70)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1c3fbf6dc16a7a70)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1c3fbf6dc16a7a70)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1c3fbf6dc16a7a70)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1c3fbf6dc16a7a70)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1c3fbf6dc16a7a70)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1c3fbf6dc16a7a70)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1c3fbf6dc16a7a70)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1c3fbf6dc16a7a70)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1c3fbf6dc16a7a70)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1c3fbf6dc16a7a70)]
    fn rust_1c3fbf6dc16a7a70(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1c3fbf6dc16a7a70"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1c3fbf6dc16a7a70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1C3FBF6DC16A7A70,
        GROUP_NAME,
        "count_rust_a_z0_9_a_1c3fbf6dc16a7a70"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1c3fbf6dc16a7a70)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1c3fbf6dc16a7a70)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1c3fbf6dc16a7a70)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1c3fbf6dc16a7a70)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1c3fbf6dc16a7a70)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1c3fbf6dc16a7a70)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1c3fbf6dc16a7a70)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1c3fbf6dc16a7a70)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1c3fbf6dc16a7a70)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1c3fbf6dc16a7a70)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1c3fbf6dc16a7a70)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1c3fbf6dc16a7a70)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1c3fbf6dc16a7a70)]
    fn reference_1c3fbf6dc16a7a70(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1c3fbf6dc16a7a70"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4bf9c1a262d01a72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4BF9C1A262D01A72,
        GROUP_NAME,
        "count_rust_0_9_0_9_4bf9c1a262d01a72"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4bf9c1a262d01a72)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4bf9c1a262d01a72)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4bf9c1a262d01a72)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4bf9c1a262d01a72)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4bf9c1a262d01a72)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4bf9c1a262d01a72)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4bf9c1a262d01a72)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4bf9c1a262d01a72)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4bf9c1a262d01a72)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4bf9c1a262d01a72)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4bf9c1a262d01a72)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4bf9c1a262d01a72)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4bf9c1a262d01a72)]
    fn rust_4bf9c1a262d01a72(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4bf9c1a262d01a72"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4bf9c1a262d01a72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4BF9C1A262D01A72,
        GROUP_NAME,
        "count_rust_0_9_0_9_4bf9c1a262d01a72"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4bf9c1a262d01a72)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4bf9c1a262d01a72)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4bf9c1a262d01a72)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4bf9c1a262d01a72)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4bf9c1a262d01a72)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4bf9c1a262d01a72)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4bf9c1a262d01a72)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4bf9c1a262d01a72)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4bf9c1a262d01a72)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4bf9c1a262d01a72)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4bf9c1a262d01a72)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4bf9c1a262d01a72)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4bf9c1a262d01a72)]
    fn reference_4bf9c1a262d01a72(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4bf9c1a262d01a72"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f70dea479efbdd2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F70DEA479EFBDD2B,
        GROUP_NAME,
        "count_python_0_9_st_nd_f70dea479efbdd2b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f70dea479efbdd2b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f70dea479efbdd2b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f70dea479efbdd2b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f70dea479efbdd2b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f70dea479efbdd2b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f70dea479efbdd2b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f70dea479efbdd2b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f70dea479efbdd2b)]
    #[bench::space_run(args = (8usize), setup = setup_native_f70dea479efbdd2b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f70dea479efbdd2b)]
    #[bench::alternating(args = (10usize), setup = setup_native_f70dea479efbdd2b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f70dea479efbdd2b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f70dea479efbdd2b)]
    fn native_f70dea479efbdd2b(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f70dea479efbdd2b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f70dea479efbdd2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F70DEA479EFBDD2B,
        GROUP_NAME,
        "count_rust_0_9_st_nd_f70dea479efbdd2b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f70dea479efbdd2b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f70dea479efbdd2b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f70dea479efbdd2b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f70dea479efbdd2b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f70dea479efbdd2b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f70dea479efbdd2b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f70dea479efbdd2b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f70dea479efbdd2b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f70dea479efbdd2b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f70dea479efbdd2b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f70dea479efbdd2b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f70dea479efbdd2b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f70dea479efbdd2b)]
    fn rust_f70dea479efbdd2b(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f70dea479efbdd2b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f70dea479efbdd2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F70DEA479EFBDD2B,
        GROUP_NAME,
        "count_rust_0_9_st_nd_f70dea479efbdd2b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f70dea479efbdd2b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f70dea479efbdd2b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f70dea479efbdd2b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f70dea479efbdd2b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f70dea479efbdd2b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f70dea479efbdd2b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f70dea479efbdd2b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f70dea479efbdd2b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f70dea479efbdd2b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f70dea479efbdd2b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f70dea479efbdd2b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f70dea479efbdd2b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f70dea479efbdd2b)]
    fn reference_f70dea479efbdd2b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f70dea479efbdd2b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f033f701137f2ca2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F033F701137F2CA2,
        GROUP_NAME,
        "count_rust_i_0_9a_f_f033f701137f2ca2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f033f701137f2ca2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f033f701137f2ca2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f033f701137f2ca2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f033f701137f2ca2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f033f701137f2ca2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f033f701137f2ca2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f033f701137f2ca2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f033f701137f2ca2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f033f701137f2ca2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f033f701137f2ca2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f033f701137f2ca2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f033f701137f2ca2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f033f701137f2ca2)]
    fn rust_f033f701137f2ca2(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f033f701137f2ca2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f033f701137f2ca2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F033F701137F2CA2,
        GROUP_NAME,
        "count_rust_i_0_9a_f_f033f701137f2ca2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f033f701137f2ca2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f033f701137f2ca2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f033f701137f2ca2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f033f701137f2ca2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f033f701137f2ca2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f033f701137f2ca2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f033f701137f2ca2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f033f701137f2ca2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f033f701137f2ca2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f033f701137f2ca2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f033f701137f2ca2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f033f701137f2ca2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f033f701137f2ca2)]
    fn reference_f033f701137f2ca2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f033f701137f2ca2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_046dd406d0f30984(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_046DD406D0F30984, GROUP_NAME, "count_rust_a_z_046dd406d0f30984")]
    #[bench::empty(args = (0usize), setup = setup_rust_046dd406d0f30984)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_046dd406d0f30984)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_046dd406d0f30984)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_046dd406d0f30984)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_046dd406d0f30984)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_046dd406d0f30984)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_046dd406d0f30984)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_046dd406d0f30984)]
    #[bench::space_run(args = (8usize), setup = setup_rust_046dd406d0f30984)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_046dd406d0f30984)]
    #[bench::alternating(args = (10usize), setup = setup_rust_046dd406d0f30984)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_046dd406d0f30984)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_046dd406d0f30984)]
    fn rust_046dd406d0f30984(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_046dd406d0f30984"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_046dd406d0f30984(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_046DD406D0F30984,
        GROUP_NAME,
        "count_rust_a_z_046dd406d0f30984"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_046dd406d0f30984)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_046dd406d0f30984)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_046dd406d0f30984)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_046dd406d0f30984)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_046dd406d0f30984)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_046dd406d0f30984)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_046dd406d0f30984)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_046dd406d0f30984)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_046dd406d0f30984)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_046dd406d0f30984)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_046dd406d0f30984)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_046dd406d0f30984)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_046dd406d0f30984)]
    fn reference_046dd406d0f30984(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_046dd406d0f30984"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7bff4a1665dba1f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7BFF4A1665DBA1F7,
        GROUP_NAME,
        "count_python_0_9_0_9_7bff4a1665dba1f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7bff4a1665dba1f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7bff4a1665dba1f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7bff4a1665dba1f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7bff4a1665dba1f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7bff4a1665dba1f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7bff4a1665dba1f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7bff4a1665dba1f7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7bff4a1665dba1f7)]
    #[bench::space_run(args = (8usize), setup = setup_native_7bff4a1665dba1f7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7bff4a1665dba1f7)]
    #[bench::alternating(args = (10usize), setup = setup_native_7bff4a1665dba1f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7bff4a1665dba1f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7bff4a1665dba1f7)]
    fn native_7bff4a1665dba1f7(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7bff4a1665dba1f7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7bff4a1665dba1f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7BFF4A1665DBA1F7,
        GROUP_NAME,
        "count_rust_0_9_0_9_7bff4a1665dba1f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7bff4a1665dba1f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7bff4a1665dba1f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7bff4a1665dba1f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7bff4a1665dba1f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7bff4a1665dba1f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7bff4a1665dba1f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7bff4a1665dba1f7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7bff4a1665dba1f7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7bff4a1665dba1f7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7bff4a1665dba1f7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7bff4a1665dba1f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7bff4a1665dba1f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7bff4a1665dba1f7)]
    fn rust_7bff4a1665dba1f7(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7bff4a1665dba1f7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7bff4a1665dba1f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7BFF4A1665DBA1F7,
        GROUP_NAME,
        "count_rust_0_9_0_9_7bff4a1665dba1f7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7bff4a1665dba1f7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7bff4a1665dba1f7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7bff4a1665dba1f7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7bff4a1665dba1f7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7bff4a1665dba1f7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7bff4a1665dba1f7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7bff4a1665dba1f7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7bff4a1665dba1f7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7bff4a1665dba1f7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7bff4a1665dba1f7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7bff4a1665dba1f7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7bff4a1665dba1f7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7bff4a1665dba1f7)]
    fn reference_7bff4a1665dba1f7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7bff4a1665dba1f7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b709eacc217fda0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B709EACC217FDA0B,
        GROUP_NAME,
        "count_python_x_v_p_original_b709eacc217fda0b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b709eacc217fda0b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b709eacc217fda0b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b709eacc217fda0b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b709eacc217fda0b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b709eacc217fda0b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b709eacc217fda0b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b709eacc217fda0b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b709eacc217fda0b)]
    #[bench::space_run(args = (8usize), setup = setup_native_b709eacc217fda0b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b709eacc217fda0b)]
    #[bench::alternating(args = (10usize), setup = setup_native_b709eacc217fda0b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b709eacc217fda0b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b709eacc217fda0b)]
    fn native_b709eacc217fda0b(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b709eacc217fda0b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b709eacc217fda0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B709EACC217FDA0B,
        GROUP_NAME,
        "count_rust_x_v_p_original_b709eacc217fda0b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b709eacc217fda0b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b709eacc217fda0b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b709eacc217fda0b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b709eacc217fda0b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b709eacc217fda0b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b709eacc217fda0b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b709eacc217fda0b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b709eacc217fda0b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b709eacc217fda0b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b709eacc217fda0b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b709eacc217fda0b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b709eacc217fda0b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b709eacc217fda0b)]
    fn rust_b709eacc217fda0b(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b709eacc217fda0b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b709eacc217fda0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B709EACC217FDA0B,
        GROUP_NAME,
        "count_rust_x_v_p_original_b709eacc217fda0b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b709eacc217fda0b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b709eacc217fda0b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b709eacc217fda0b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b709eacc217fda0b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b709eacc217fda0b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b709eacc217fda0b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b709eacc217fda0b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b709eacc217fda0b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b709eacc217fda0b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b709eacc217fda0b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b709eacc217fda0b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b709eacc217fda0b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b709eacc217fda0b)]
    fn reference_b709eacc217fda0b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b709eacc217fda0b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4ef572e6d00e60a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4EF572E6D00E60A1,
        GROUP_NAME,
        "count_rust_0_xx_0_9a_4ef572e6d00e60a1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4ef572e6d00e60a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4ef572e6d00e60a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4ef572e6d00e60a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4ef572e6d00e60a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4ef572e6d00e60a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4ef572e6d00e60a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4ef572e6d00e60a1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4ef572e6d00e60a1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4ef572e6d00e60a1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4ef572e6d00e60a1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4ef572e6d00e60a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4ef572e6d00e60a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4ef572e6d00e60a1)]
    fn rust_4ef572e6d00e60a1(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4ef572e6d00e60a1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4ef572e6d00e60a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4EF572E6D00E60A1,
        GROUP_NAME,
        "count_rust_0_xx_0_9a_4ef572e6d00e60a1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4ef572e6d00e60a1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4ef572e6d00e60a1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4ef572e6d00e60a1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4ef572e6d00e60a1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4ef572e6d00e60a1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4ef572e6d00e60a1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4ef572e6d00e60a1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4ef572e6d00e60a1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4ef572e6d00e60a1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4ef572e6d00e60a1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4ef572e6d00e60a1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4ef572e6d00e60a1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4ef572e6d00e60a1)]
    fn reference_4ef572e6d00e60a1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4ef572e6d00e60a1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f59bad702debeee9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F59BAD702DEBEEE9,
        GROUP_NAME,
        "count_rust_0_bb_01_01_f59bad702debeee9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f59bad702debeee9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f59bad702debeee9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f59bad702debeee9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f59bad702debeee9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f59bad702debeee9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f59bad702debeee9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f59bad702debeee9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f59bad702debeee9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f59bad702debeee9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f59bad702debeee9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f59bad702debeee9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f59bad702debeee9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f59bad702debeee9)]
    fn rust_f59bad702debeee9(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f59bad702debeee9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f59bad702debeee9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F59BAD702DEBEEE9,
        GROUP_NAME,
        "count_rust_0_bb_01_01_f59bad702debeee9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f59bad702debeee9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f59bad702debeee9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f59bad702debeee9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f59bad702debeee9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f59bad702debeee9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f59bad702debeee9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f59bad702debeee9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f59bad702debeee9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f59bad702debeee9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f59bad702debeee9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f59bad702debeee9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f59bad702debeee9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f59bad702debeee9)]
    fn reference_f59bad702debeee9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f59bad702debeee9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6ee92069384c99d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6EE92069384C99D2,
        GROUP_NAME,
        "count_rust_a_z0_9_a_6ee92069384c99d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6ee92069384c99d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6ee92069384c99d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6ee92069384c99d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6ee92069384c99d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6ee92069384c99d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6ee92069384c99d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6ee92069384c99d2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6ee92069384c99d2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6ee92069384c99d2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6ee92069384c99d2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6ee92069384c99d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6ee92069384c99d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6ee92069384c99d2)]
    fn rust_6ee92069384c99d2(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6ee92069384c99d2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6ee92069384c99d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6EE92069384C99D2,
        GROUP_NAME,
        "count_rust_a_z0_9_a_6ee92069384c99d2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6ee92069384c99d2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6ee92069384c99d2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6ee92069384c99d2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6ee92069384c99d2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6ee92069384c99d2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6ee92069384c99d2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6ee92069384c99d2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6ee92069384c99d2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6ee92069384c99d2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6ee92069384c99d2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6ee92069384c99d2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6ee92069384c99d2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6ee92069384c99d2)]
    fn reference_6ee92069384c99d2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6ee92069384c99d2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a8fd7f2105f3f418(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A8FD7F2105F3F418,
        GROUP_NAME,
        "count_python_0_0_7_0_a8fd7f2105f3f418"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a8fd7f2105f3f418)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a8fd7f2105f3f418)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a8fd7f2105f3f418)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a8fd7f2105f3f418)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a8fd7f2105f3f418)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a8fd7f2105f3f418)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a8fd7f2105f3f418)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a8fd7f2105f3f418)]
    #[bench::space_run(args = (8usize), setup = setup_native_a8fd7f2105f3f418)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a8fd7f2105f3f418)]
    #[bench::alternating(args = (10usize), setup = setup_native_a8fd7f2105f3f418)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a8fd7f2105f3f418)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a8fd7f2105f3f418)]
    fn native_a8fd7f2105f3f418(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a8fd7f2105f3f418"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a8fd7f2105f3f418(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A8FD7F2105F3F418,
        GROUP_NAME,
        "count_rust_0_0_7_0_a8fd7f2105f3f418"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a8fd7f2105f3f418)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a8fd7f2105f3f418)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a8fd7f2105f3f418)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a8fd7f2105f3f418)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a8fd7f2105f3f418)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a8fd7f2105f3f418)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a8fd7f2105f3f418)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a8fd7f2105f3f418)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a8fd7f2105f3f418)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a8fd7f2105f3f418)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a8fd7f2105f3f418)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a8fd7f2105f3f418)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a8fd7f2105f3f418)]
    fn rust_a8fd7f2105f3f418(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a8fd7f2105f3f418"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a8fd7f2105f3f418(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A8FD7F2105F3F418,
        GROUP_NAME,
        "count_rust_0_0_7_0_a8fd7f2105f3f418"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a8fd7f2105f3f418)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a8fd7f2105f3f418)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a8fd7f2105f3f418)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a8fd7f2105f3f418)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a8fd7f2105f3f418)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a8fd7f2105f3f418)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a8fd7f2105f3f418)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a8fd7f2105f3f418)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a8fd7f2105f3f418)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a8fd7f2105f3f418)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a8fd7f2105f3f418)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a8fd7f2105f3f418)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a8fd7f2105f3f418)]
    fn reference_a8fd7f2105f3f418(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a8fd7f2105f3f418"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f49fbd7b584ed3b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F49FBD7B584ED3B6, GROUP_NAME, "count_rust_t_n_t_f49fbd7b584ed3b6")]
    #[bench::empty(args = (0usize), setup = setup_rust_f49fbd7b584ed3b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f49fbd7b584ed3b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f49fbd7b584ed3b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f49fbd7b584ed3b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f49fbd7b584ed3b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f49fbd7b584ed3b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f49fbd7b584ed3b6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f49fbd7b584ed3b6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f49fbd7b584ed3b6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f49fbd7b584ed3b6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f49fbd7b584ed3b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f49fbd7b584ed3b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f49fbd7b584ed3b6)]
    fn rust_f49fbd7b584ed3b6(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f49fbd7b584ed3b6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f49fbd7b584ed3b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F49FBD7B584ED3B6,
        GROUP_NAME,
        "count_rust_t_n_t_f49fbd7b584ed3b6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f49fbd7b584ed3b6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f49fbd7b584ed3b6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f49fbd7b584ed3b6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f49fbd7b584ed3b6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f49fbd7b584ed3b6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f49fbd7b584ed3b6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f49fbd7b584ed3b6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f49fbd7b584ed3b6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f49fbd7b584ed3b6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f49fbd7b584ed3b6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f49fbd7b584ed3b6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f49fbd7b584ed3b6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f49fbd7b584ed3b6)]
    fn reference_f49fbd7b584ed3b6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f49fbd7b584ed3b6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2bfdf458e64ea106(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2BFDF458E64EA106,
        GROUP_NAME,
        "count_rust_sqlalchemy_a_z_0_2bfdf458e64ea106"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2bfdf458e64ea106)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2bfdf458e64ea106)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2bfdf458e64ea106)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2bfdf458e64ea106)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2bfdf458e64ea106)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2bfdf458e64ea106)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2bfdf458e64ea106)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2bfdf458e64ea106)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2bfdf458e64ea106)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2bfdf458e64ea106)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2bfdf458e64ea106)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2bfdf458e64ea106)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2bfdf458e64ea106)]
    fn rust_2bfdf458e64ea106(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2bfdf458e64ea106"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2bfdf458e64ea106(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2BFDF458E64EA106,
        GROUP_NAME,
        "count_rust_sqlalchemy_a_z_0_2bfdf458e64ea106"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2bfdf458e64ea106)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2bfdf458e64ea106)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2bfdf458e64ea106)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2bfdf458e64ea106)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2bfdf458e64ea106)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2bfdf458e64ea106)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2bfdf458e64ea106)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2bfdf458e64ea106)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2bfdf458e64ea106)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2bfdf458e64ea106)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2bfdf458e64ea106)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2bfdf458e64ea106)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2bfdf458e64ea106)]
    fn reference_2bfdf458e64ea106(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2bfdf458e64ea106"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a4c846798ac986dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A4C846798AC986DD,
        GROUP_NAME,
        "count_rust_decimal_0_9_0_a4c846798ac986dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a4c846798ac986dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a4c846798ac986dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a4c846798ac986dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a4c846798ac986dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a4c846798ac986dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a4c846798ac986dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a4c846798ac986dd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a4c846798ac986dd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a4c846798ac986dd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a4c846798ac986dd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a4c846798ac986dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a4c846798ac986dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a4c846798ac986dd)]
    fn rust_a4c846798ac986dd(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a4c846798ac986dd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a4c846798ac986dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A4C846798AC986DD,
        GROUP_NAME,
        "count_rust_decimal_0_9_0_a4c846798ac986dd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a4c846798ac986dd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a4c846798ac986dd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a4c846798ac986dd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a4c846798ac986dd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a4c846798ac986dd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a4c846798ac986dd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a4c846798ac986dd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a4c846798ac986dd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a4c846798ac986dd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a4c846798ac986dd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a4c846798ac986dd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a4c846798ac986dd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a4c846798ac986dd)]
    fn reference_a4c846798ac986dd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a4c846798ac986dd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b739a8fcf663a2ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B739A8FCF663A2FF,
        GROUP_NAME,
        "count_rust_https_http_or_https_b739a8fcf663a2ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b739a8fcf663a2ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b739a8fcf663a2ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b739a8fcf663a2ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b739a8fcf663a2ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b739a8fcf663a2ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b739a8fcf663a2ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b739a8fcf663a2ff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b739a8fcf663a2ff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b739a8fcf663a2ff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b739a8fcf663a2ff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b739a8fcf663a2ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b739a8fcf663a2ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b739a8fcf663a2ff)]
    fn rust_b739a8fcf663a2ff(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b739a8fcf663a2ff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b739a8fcf663a2ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B739A8FCF663A2FF,
        GROUP_NAME,
        "count_rust_https_http_or_https_b739a8fcf663a2ff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b739a8fcf663a2ff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b739a8fcf663a2ff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b739a8fcf663a2ff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b739a8fcf663a2ff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b739a8fcf663a2ff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b739a8fcf663a2ff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b739a8fcf663a2ff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b739a8fcf663a2ff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b739a8fcf663a2ff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b739a8fcf663a2ff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b739a8fcf663a2ff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b739a8fcf663a2ff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b739a8fcf663a2ff)]
    fn reference_b739a8fcf663a2ff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b739a8fcf663a2ff"
        );
        std::hint::black_box(result)
    }
    fn setup_native_43913e2fe76ccebd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_43913E2FE76CCEBD,
        GROUP_NAME,
        "count_python_a_za_z_a_43913e2fe76ccebd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_43913e2fe76ccebd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_43913e2fe76ccebd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_43913e2fe76ccebd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_43913e2fe76ccebd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_43913e2fe76ccebd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_43913e2fe76ccebd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_43913e2fe76ccebd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_43913e2fe76ccebd)]
    #[bench::space_run(args = (8usize), setup = setup_native_43913e2fe76ccebd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_43913e2fe76ccebd)]
    #[bench::alternating(args = (10usize), setup = setup_native_43913e2fe76ccebd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_43913e2fe76ccebd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_43913e2fe76ccebd)]
    fn native_43913e2fe76ccebd(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_43913e2fe76ccebd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_43913e2fe76ccebd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_43913E2FE76CCEBD,
        GROUP_NAME,
        "count_rust_a_za_z_a_43913e2fe76ccebd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_43913e2fe76ccebd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_43913e2fe76ccebd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_43913e2fe76ccebd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_43913e2fe76ccebd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_43913e2fe76ccebd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_43913e2fe76ccebd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_43913e2fe76ccebd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_43913e2fe76ccebd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_43913e2fe76ccebd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_43913e2fe76ccebd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_43913e2fe76ccebd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_43913e2fe76ccebd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_43913e2fe76ccebd)]
    fn rust_43913e2fe76ccebd(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_43913e2fe76ccebd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_43913e2fe76ccebd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_43913E2FE76CCEBD,
        GROUP_NAME,
        "count_rust_a_za_z_a_43913e2fe76ccebd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_43913e2fe76ccebd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_43913e2fe76ccebd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_43913e2fe76ccebd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_43913e2fe76ccebd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_43913e2fe76ccebd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_43913e2fe76ccebd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_43913e2fe76ccebd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_43913e2fe76ccebd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_43913e2fe76ccebd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_43913e2fe76ccebd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_43913e2fe76ccebd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_43913e2fe76ccebd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_43913e2fe76ccebd)]
    fn reference_43913e2fe76ccebd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_43913e2fe76ccebd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6f71a30d633e6397(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6F71A30D633E6397,
        GROUP_NAME,
        "count_python_0_x_0_9a_6f71a30d633e6397"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6f71a30d633e6397)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6f71a30d633e6397)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6f71a30d633e6397)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6f71a30d633e6397)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6f71a30d633e6397)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6f71a30d633e6397)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6f71a30d633e6397)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6f71a30d633e6397)]
    #[bench::space_run(args = (8usize), setup = setup_native_6f71a30d633e6397)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6f71a30d633e6397)]
    #[bench::alternating(args = (10usize), setup = setup_native_6f71a30d633e6397)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6f71a30d633e6397)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6f71a30d633e6397)]
    fn native_6f71a30d633e6397(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6f71a30d633e6397"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6f71a30d633e6397(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6F71A30D633E6397,
        GROUP_NAME,
        "count_rust_0_x_0_9a_6f71a30d633e6397"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6f71a30d633e6397)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6f71a30d633e6397)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6f71a30d633e6397)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6f71a30d633e6397)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6f71a30d633e6397)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6f71a30d633e6397)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6f71a30d633e6397)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6f71a30d633e6397)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6f71a30d633e6397)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6f71a30d633e6397)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6f71a30d633e6397)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6f71a30d633e6397)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6f71a30d633e6397)]
    fn rust_6f71a30d633e6397(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6f71a30d633e6397"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6f71a30d633e6397(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6F71A30D633E6397,
        GROUP_NAME,
        "count_rust_0_x_0_9a_6f71a30d633e6397"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6f71a30d633e6397)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6f71a30d633e6397)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6f71a30d633e6397)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6f71a30d633e6397)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6f71a30d633e6397)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6f71a30d633e6397)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6f71a30d633e6397)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6f71a30d633e6397)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6f71a30d633e6397)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6f71a30d633e6397)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6f71a30d633e6397)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6f71a30d633e6397)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6f71a30d633e6397)]
    fn reference_6f71a30d633e6397(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6f71a30d633e6397"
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
                criterion::BenchmarkId::new(NATIVE_7EF1DB9BC783CC5F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7ef1db9bc783cc5f(regime);
                    bencher.iter(|| native_7ef1db9bc783cc5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7EF1DB9BC783CC5F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7ef1db9bc783cc5f(regime);
                    bencher.iter(|| rust_7ef1db9bc783cc5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7EF1DB9BC783CC5F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7ef1db9bc783cc5f(regime);
                    bencher.iter(|| reference_7ef1db9bc783cc5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_915BCD9FFE7EF814.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_915bcd9ffe7ef814(regime);
                    bencher.iter(|| native_915bcd9ffe7ef814(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_915BCD9FFE7EF814.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_915bcd9ffe7ef814(regime);
                    bencher.iter(|| rust_915bcd9ffe7ef814(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_915BCD9FFE7EF814.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_915bcd9ffe7ef814(regime);
                    bencher.iter(|| reference_915bcd9ffe7ef814(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6F92D757E1865FDC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6f92d757e1865fdc(regime);
                    bencher.iter(|| rust_6f92d757e1865fdc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6F92D757E1865FDC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6f92d757e1865fdc(regime);
                    bencher.iter(|| reference_6f92d757e1865fdc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_60FABCC967A551F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_60fabcc967a551f4(regime);
                    bencher.iter(|| rust_60fabcc967a551f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_60FABCC967A551F4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_60fabcc967a551f4(regime);
                    bencher.iter(|| reference_60fabcc967a551f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_764C9926F0161622.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_764c9926f0161622(regime);
                    bencher.iter(|| native_764c9926f0161622(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_764C9926F0161622.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_764c9926f0161622(regime);
                    bencher.iter(|| rust_764c9926f0161622(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_764C9926F0161622.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_764c9926f0161622(regime);
                    bencher.iter(|| reference_764c9926f0161622(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3EB2FB9606CDB74B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3eb2fb9606cdb74b(regime);
                    bencher.iter(|| native_3eb2fb9606cdb74b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3EB2FB9606CDB74B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3eb2fb9606cdb74b(regime);
                    bencher.iter(|| rust_3eb2fb9606cdb74b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3EB2FB9606CDB74B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3eb2fb9606cdb74b(regime);
                    bencher.iter(|| reference_3eb2fb9606cdb74b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E42EF9BF1C8174D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e42ef9bf1c8174d5(regime);
                    bencher.iter(|| rust_e42ef9bf1c8174d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E42EF9BF1C8174D5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e42ef9bf1c8174d5(regime);
                    bencher.iter(|| reference_e42ef9bf1c8174d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1C3FBF6DC16A7A70.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1c3fbf6dc16a7a70(regime);
                    bencher.iter(|| rust_1c3fbf6dc16a7a70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1C3FBF6DC16A7A70.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1c3fbf6dc16a7a70(regime);
                    bencher.iter(|| reference_1c3fbf6dc16a7a70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4BF9C1A262D01A72.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4bf9c1a262d01a72(regime);
                    bencher.iter(|| rust_4bf9c1a262d01a72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4BF9C1A262D01A72.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4bf9c1a262d01a72(regime);
                    bencher.iter(|| reference_4bf9c1a262d01a72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F70DEA479EFBDD2B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f70dea479efbdd2b(regime);
                    bencher.iter(|| native_f70dea479efbdd2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F70DEA479EFBDD2B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f70dea479efbdd2b(regime);
                    bencher.iter(|| rust_f70dea479efbdd2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F70DEA479EFBDD2B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f70dea479efbdd2b(regime);
                    bencher.iter(|| reference_f70dea479efbdd2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F033F701137F2CA2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f033f701137f2ca2(regime);
                    bencher.iter(|| rust_f033f701137f2ca2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F033F701137F2CA2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f033f701137f2ca2(regime);
                    bencher.iter(|| reference_f033f701137f2ca2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_046DD406D0F30984.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_046dd406d0f30984(regime);
                    bencher.iter(|| rust_046dd406d0f30984(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_046DD406D0F30984.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_046dd406d0f30984(regime);
                    bencher.iter(|| reference_046dd406d0f30984(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7BFF4A1665DBA1F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7bff4a1665dba1f7(regime);
                    bencher.iter(|| native_7bff4a1665dba1f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7BFF4A1665DBA1F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7bff4a1665dba1f7(regime);
                    bencher.iter(|| rust_7bff4a1665dba1f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7BFF4A1665DBA1F7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7bff4a1665dba1f7(regime);
                    bencher.iter(|| reference_7bff4a1665dba1f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B709EACC217FDA0B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b709eacc217fda0b(regime);
                    bencher.iter(|| native_b709eacc217fda0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B709EACC217FDA0B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b709eacc217fda0b(regime);
                    bencher.iter(|| rust_b709eacc217fda0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B709EACC217FDA0B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b709eacc217fda0b(regime);
                    bencher.iter(|| reference_b709eacc217fda0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4EF572E6D00E60A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4ef572e6d00e60a1(regime);
                    bencher.iter(|| rust_4ef572e6d00e60a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4EF572E6D00E60A1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4ef572e6d00e60a1(regime);
                    bencher.iter(|| reference_4ef572e6d00e60a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F59BAD702DEBEEE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f59bad702debeee9(regime);
                    bencher.iter(|| rust_f59bad702debeee9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F59BAD702DEBEEE9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f59bad702debeee9(regime);
                    bencher.iter(|| reference_f59bad702debeee9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6EE92069384C99D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6ee92069384c99d2(regime);
                    bencher.iter(|| rust_6ee92069384c99d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6EE92069384C99D2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6ee92069384c99d2(regime);
                    bencher.iter(|| reference_6ee92069384c99d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A8FD7F2105F3F418.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a8fd7f2105f3f418(regime);
                    bencher.iter(|| native_a8fd7f2105f3f418(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A8FD7F2105F3F418.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a8fd7f2105f3f418(regime);
                    bencher.iter(|| rust_a8fd7f2105f3f418(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A8FD7F2105F3F418.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a8fd7f2105f3f418(regime);
                    bencher.iter(|| reference_a8fd7f2105f3f418(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F49FBD7B584ED3B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f49fbd7b584ed3b6(regime);
                    bencher.iter(|| rust_f49fbd7b584ed3b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F49FBD7B584ED3B6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f49fbd7b584ed3b6(regime);
                    bencher.iter(|| reference_f49fbd7b584ed3b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2BFDF458E64EA106.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2bfdf458e64ea106(regime);
                    bencher.iter(|| rust_2bfdf458e64ea106(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2BFDF458E64EA106.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2bfdf458e64ea106(regime);
                    bencher.iter(|| reference_2bfdf458e64ea106(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A4C846798AC986DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a4c846798ac986dd(regime);
                    bencher.iter(|| rust_a4c846798ac986dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A4C846798AC986DD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a4c846798ac986dd(regime);
                    bencher.iter(|| reference_a4c846798ac986dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B739A8FCF663A2FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b739a8fcf663a2ff(regime);
                    bencher.iter(|| rust_b739a8fcf663a2ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B739A8FCF663A2FF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b739a8fcf663a2ff(regime);
                    bencher.iter(|| reference_b739a8fcf663a2ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_43913E2FE76CCEBD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_43913e2fe76ccebd(regime);
                    bencher.iter(|| native_43913e2fe76ccebd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_43913E2FE76CCEBD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_43913e2fe76ccebd(regime);
                    bencher.iter(|| rust_43913e2fe76ccebd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_43913E2FE76CCEBD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_43913e2fe76ccebd(regime);
                    bencher.iter(|| reference_43913e2fe76ccebd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6F71A30D633E6397.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6f71a30d633e6397(regime);
                    bencher.iter(|| native_6f71a30d633e6397(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6F71A30D633E6397.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6f71a30d633e6397(regime);
                    bencher.iter(|| rust_6f71a30d633e6397(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6F71A30D633E6397.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6f71a30d633e6397(regime);
                    bencher.iter(|| reference_6f71a30d633e6397(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_7EF1DB9BC783CC5F , RUST_7EF1DB9BC783CC5F , REFERENCE_7EF1DB9BC783CC5F , NATIVE_915BCD9FFE7EF814 , RUST_915BCD9FFE7EF814 , REFERENCE_915BCD9FFE7EF814 , RUST_6F92D757E1865FDC , REFERENCE_6F92D757E1865FDC , RUST_60FABCC967A551F4 , REFERENCE_60FABCC967A551F4 , NATIVE_764C9926F0161622 , RUST_764C9926F0161622 , REFERENCE_764C9926F0161622 , NATIVE_3EB2FB9606CDB74B , RUST_3EB2FB9606CDB74B , REFERENCE_3EB2FB9606CDB74B , RUST_E42EF9BF1C8174D5 , REFERENCE_E42EF9BF1C8174D5 , RUST_1C3FBF6DC16A7A70 , REFERENCE_1C3FBF6DC16A7A70 , RUST_4BF9C1A262D01A72 , REFERENCE_4BF9C1A262D01A72 , NATIVE_F70DEA479EFBDD2B , RUST_F70DEA479EFBDD2B , REFERENCE_F70DEA479EFBDD2B , RUST_F033F701137F2CA2 , REFERENCE_F033F701137F2CA2 , RUST_046DD406D0F30984 , REFERENCE_046DD406D0F30984 , NATIVE_7BFF4A1665DBA1F7 , RUST_7BFF4A1665DBA1F7 , REFERENCE_7BFF4A1665DBA1F7 , NATIVE_B709EACC217FDA0B , RUST_B709EACC217FDA0B , REFERENCE_B709EACC217FDA0B , RUST_4EF572E6D00E60A1 , REFERENCE_4EF572E6D00E60A1 , RUST_F59BAD702DEBEEE9 , REFERENCE_F59BAD702DEBEEE9 , RUST_6EE92069384C99D2 , REFERENCE_6EE92069384C99D2 , NATIVE_A8FD7F2105F3F418 , RUST_A8FD7F2105F3F418 , REFERENCE_A8FD7F2105F3F418 , RUST_F49FBD7B584ED3B6 , REFERENCE_F49FBD7B584ED3B6 , RUST_2BFDF458E64EA106 , REFERENCE_2BFDF458E64EA106 , RUST_A4C846798AC986DD , REFERENCE_A4C846798AC986DD , RUST_B739A8FCF663A2FF , REFERENCE_B739A8FCF663A2FF , NATIVE_43913E2FE76CCEBD , RUST_43913E2FE76CCEBD , REFERENCE_43913E2FE76CCEBD , NATIVE_6F71A30D633E6397 , RUST_6F71A30D633E6397 , REFERENCE_6F71A30D633E6397] , } , } ,);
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
