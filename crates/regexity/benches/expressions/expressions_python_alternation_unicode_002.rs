//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_alternation_unicode_002";
regexity::regex!(
    Native0,
    "include-system-site-packages\\s*=\\s*(?P<value>true|false)",
    dialect = Python
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "include-system-site-packages\\s*=\\s*(?P<value>true|false)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "\\[PLAN MODE\\].*(?:status|show status)",
    dialect = Python
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "\\[PLAN MODE\\].*(?:status|show status)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "\n    ((?:u8)|u|U|L)?\n    '(\n      (?:[^\\\\'])\n    | (\\\\(\n        (?:['\"?\\\\abfnrtv])\n      | (?:[0-7]{1,3})\n      | (?:x[0-9a-fA-F]{2})\n      | (?:u[0-9a-fA-F]{4})\n      | (?:U[0-9a-fA-F]{8})\n      ))\n    )'\n    ",
    dialect = Python
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "\n    ((?:u8)|u|U|L)?\n    '(\n      (?:[^\\\\'])\n    | (\\\\(\n        (?:['\"?\\\\abfnrtv])\n      | (?:[0-7]{1,3})\n      | (?:x[0-9a-fA-F]{2})\n      | (?:u[0-9a-fA-F]{4})\n      | (?:U[0-9a-fA-F]{8})\n      ))\n    )'\n    ",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "https?://(?:www\\.|)github.com/(?P<user>\\S+)/(?P<repo>\\S+)/pull/(?P<ticket>\\d+)",
    dialect = Python
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "https?://(?:www\\.|)github.com/(?P<user>\\S+)/(?P<repo>\\S+)/pull/(?P<ticket>\\d+)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "self_attn.in_proj_(weight|bias)", dialect = Python);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "self_attn.in_proj_(weight|bias)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "typing.(?:Dict|List|Set|.*Mapping|.*Sequence|.*Set)",
    dialect = Python
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "typing.(?:Dict|List|Set|.*Mapping|.*Sequence|.*Set)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\\\(?:([0-3][0-7][0-7])|(.))", dialect = Python);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\\\(?:([0-3][0-7][0-7])|(.))", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "(?sx)<object\n            (?:\n                [^>]+?class=[\\'\"][^>]*?BrightcoveExperience.*?[\\'\"] |\n                [^>]*?>\\s*<param\\s+name=\"movie\"\\s+value=\"https?://[^/]*brightcove\\.com/\n            ).+?>\\s*</object>",
    dialect = Python
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "(?sx)<object\n            (?:\n                [^>]+?class=[\\'\"][^>]*?BrightcoveExperience.*?[\\'\"] |\n                [^>]*?>\\s*<param\\s+name=\"movie\"\\s+value=\"https?://[^/]*brightcove\\.com/\n            ).+?>\\s*</object>",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "&#(?:[0-9]+|[xX][0-9a-fA-F]+)[^0-9a-fA-F]",
    dialect = Python
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "&#(?:[0-9]+|[xX][0-9a-fA-F]+)[^0-9a-fA-F]",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "(?:[A-Za-z]:[/\\\\]+(?i:Users)[/\\\\]+|/(?:home|Users)/+)[^/\\\\]+",
    dialect = Python
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "(?:[A-Za-z]:[/\\\\]+(?i:Users)[/\\\\]+|/(?:home|Users)/+)[^/\\\\]+",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "(?:/|~/?|[A-Za-z]:\\\\)[^\\s`'\\\")\\]}<>]+",
    dialect = Python
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "(?:/|~/?|[A-Za-z]:\\\\)[^\\s`'\\\")\\]}<>]+",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "(?:Fix|Add)\\s+Extractors?", dialect = Python);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "(?:Fix|Add)\\s+Extractors?", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "(?:Unit serial|Serial) number:\\s+(\\w+)",
    dialect = Python
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "(?:Unit serial|Serial) number:\\s+(\\w+)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "(?:SELECT|UPDATE|DELETE|INSERT \\d+) (\\d+)",
    dialect = Python
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "(?:SELECT|UPDATE|DELETE|INSERT \\d+) (\\d+)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "(<!--.*?-->)|(<[^>]*>)|([^<]+)", dialect = Python);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "(<!--.*?-->)|(<[^>]*>)|([^<]+)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\s*,\\s*|\\s+", dialect = Python);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\s*,\\s*|\\s+", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    ".*\\(#?(?P<ticket1>\\d+)\\)|\\(backport of #?(?P<ticket2>\\d+)\\).*",
    dialect = Python
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    ".*\\(#?(?P<ticket1>\\d+)\\)|\\(backport of #?(?P<ticket2>\\d+)\\).*",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "[-+]?\\d*\\.\\d+|\\d+", dialect = Python);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "[-+]?\\d*\\.\\d+|\\d+", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\s?=\\s?|: ", dialect = Python);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\s?=\\s?|: ", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "[^/\\\\,{]\\*\\*|\\*\\*[^/\\\\,}]",
    dialect = Python
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "[^/\\\\,{]\\*\\*|\\*\\*[^/\\\\,}]", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "(?:\"(.+?)\")|([a-z0-9_]+)", dialect = Python);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "(?:\"(.+?)\")|([a-z0-9_]+)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\((\\D+)\\)|,\\s*(\\D+)", dialect = Python);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\((\\D+)\\)|,\\s*(\\D+)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "\n(?:\\x1b[0-?])|\n(?:\\x1b\\](.*?)\\x1b\\\\)|\n(?:\\x1b([(@-Z\\\\-_]|\\[[0-?]*[ -/]*[@-~]))\n",
    dialect = Python
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "\n(?:\\x1b[0-?])|\n(?:\\x1b\\](.*?)\\x1b\\\\)|\n(?:\\x1b([(@-Z\\\\-_]|\\[[0-?]*[ -/]*[@-~]))\n",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\".+?\"|\\S+", dialect = Python);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\".+?\"|\\S+", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "developer\\s+mode|dan\\s+mode|jailbreak",
    dialect = Python
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "developer\\s+mode|dan\\s+mode|jailbreak",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "\\{\\{.*?\\}\\}|\\{%.*?%\\}|\\{#.*?#\\}",
    dialect = Python
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "\\{\\{.*?\\}\\}|\\{%.*?%\\}|\\{#.*?#\\}",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "(?:\"[^\"]*[\"\\n]|'[^']*['\\n])",
    dialect = Python
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "(?:\"[^\"]*[\"\\n]|'[^']*['\\n])", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "(?:\\\"\\\"\\\"[\\s\\S]*\\\"\\\"\\\"|'''[\\s\\S]*''')",
    dialect = Python
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "(?:\\\"\\\"\\\"[\\s\\S]*\\\"\\\"\\\"|'''[\\s\\S]*''')",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "2\\s*\\+\\s*2|two plus two", dialect = Python);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "2\\s*\\+\\s*2|two plus two", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "list.*issues.*(?:nearai|ironclaw)|github.*issues",
    dialect = Python
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "list.*issues.*(?:nearai|ironclaw)|github.*issues",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "list.*(?:google|drive).*files|show.*drive",
    dialect = Python
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "list.*(?:google|drive).*files|show.*drive",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "\"(?:\\\\.|[^\\\\\"\\n])*\"|\\'[^\\'\\n]*\\'",
    dialect = Python
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "\"(?:\\\\.|[^\\\\\"\\n])*\"|\\'[^\\'\\n]*\\'",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 13473usize,
        id: "9acea75c94fa868c",
        pattern: "include-system-site-packages\\s*=\\s*(?P<value>true|false)",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_internal/utils/virtualenv.py#L9",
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
        index: 15261usize,
        id: "c1a3766defcc3918",
        pattern: "\\[PLAN MODE\\].*(?:status|show status)",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L856",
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
        index: 38usize,
        id: "d864b927670a4b51",
        pattern: "\n    ((?:u8)|u|U|L)?\n    '(\n      (?:[^\\\\'])\n    | (\\\\(\n        (?:['\"?\\\\abfnrtv])\n      | (?:[0-7]{1,3})\n      | (?:x[0-9a-fA-F]{2})\n      | (?:u[0-9a-fA-F]{4})\n      | (?:U[0-9a-fA-F]{8})\n      ))\n    )'\n    ",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/util/cfamily.py#L74",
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
        index: 13417usize,
        id: "b088092acf97788b",
        pattern: "https?://(?:www\\.|)github.com/(?P<user>\\S+)/(?P<repo>\\S+)/pull/(?P<ticket>\\d+)",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/hacking/backport/backport_of_line_adder.py#L28",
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
        index: 13731usize,
        id: "b30b801b7b96d7c1",
        pattern: "self_attn.in_proj_(weight|bias)",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/models/dab_detr/convert_dab_detr_original_pytorch_checkpoint_to_pytorch.py#L155",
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
        index: 13831usize,
        id: "a807610992d5986d",
        pattern: "typing.(?:Dict|List|Set|.*Mapping|.*Sequence|.*Set)",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/util/typing.py#L213",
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
        index: 7470usize,
        id: "0f8c7b9d01807085",
        pattern: "\\\\(?:([0-3][0-7][0-7])|(.))",
        engine: "Python re",
        url: "https://github.com/aio-libs/aiohttp/blob/eb38b3cad06db0111bcfc637fae5bc6dfaa88ae9/aiohttp/_cookie_helpers.py#L122",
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
        index: 1751usize,
        id: "252a0643793a55b1",
        pattern: "(?sx)<object\n            (?:\n                [^>]+?class=[\\'\"][^>]*?BrightcoveExperience.*?[\\'\"] |\n                [^>]*?>\\s*<param\\s+name=\"movie\"\\s+value=\"https?://[^/]*brightcove\\.com/\n            ).+?>\\s*</object>",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/brightcove.py#L418",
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
        index: 420usize,
        id: "49768791cf8b7e6e",
        pattern: "&#(?:[0-9]+|[xX][0-9a-fA-F]+)[^0-9a-fA-F]",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/html/parser.py#L26",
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
        index: 15082usize,
        id: "7591a862a7fec570",
        pattern: "(?:[A-Za-z]:[/\\\\]+(?i:Users)[/\\\\]+|/(?:home|Users)/+)[^/\\\\]+",
        engine: "Python re",
        url: "https://github.com/escoffier-labs/brigade/blob/064e651f24c216dfcc197efd881f9ac66e61462e/src/brigade/runs_cmd.py#L1784",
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
        index: 15600usize,
        id: "5382fb3b6e4c6602",
        pattern: "(?:/|~/?|[A-Za-z]:\\\\)[^\\s`'\\\")\\]}<>]+",
        engine: "Python re",
        url: "https://github.com/leesy3891/delegate_agent/blob/d05a625f840adf5abc882119d13f26c0cb2db39c/agent/context_compressor.py#L231",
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
        index: 910usize,
        id: "d34636f1acaca115",
        pattern: "(?:Fix|Add)\\s+Extractors?",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/devscripts/make_changelog.py#L252",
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
        index: 924usize,
        id: "654000d1eef56dc1",
        pattern: "(?:Unit serial|Serial) number:\\s+(\\w+)",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/facts/hardware/linux.py#L697",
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
        index: 920usize,
        id: "fb131c3bad3e488d",
        pattern: "(?:SELECT|UPDATE|DELETE|INSERT \\d+) (\\d+)",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/dialects/postgresql/asyncpg.py#L608",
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
        index: 15153usize,
        id: "8170d60098cff2b1",
        pattern: "(<!--.*?-->)|(<[^>]*>)|([^<]+)",
        engine: "Python re",
        url: "https://github.com/Kumarravibhadram/chatbotcreation1/blob/f1828553c4e41eabeeb4490bec0304422f34a56c/venv/Lib/site-packages/setuptools/_vendor/jaraco/text/__init__.py#L410",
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
        index: 8220usize,
        id: "034c6673dbcf1eed",
        pattern: "\\s*,\\s*|\\s+",
        engine: "Python re",
        url: "https://github.com/sympy/sympy/blob/5746517ff8774ae6a1de9c4addd23be77161c7f8/sympy/polys/polyoptions.py#L311",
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
        index: 3480usize,
        id: "0aca14f11e057d05",
        pattern: ".*\\(#?(?P<ticket1>\\d+)\\)|\\(backport of #?(?P<ticket2>\\d+)\\).*",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/hacking/backport/backport_of_line_adder.py#L29",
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
        index: 14980usize,
        id: "bdd717d6b1fae0ea",
        pattern: "[-+]?\\d*\\.\\d+|\\d+",
        engine: "Python re",
        url: "https://github.com/sgvaze/osr_closed_set_all_you_need/blob/3258f058d4fd75cb88e23d0bd638d24b629e60d3/utils/logfile_parser.py#L16",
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
        index: 8336usize,
        id: "dfff20b0476db354",
        pattern: "\\s?=\\s?|: ",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/facts/sysctl.py#L54",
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
        index: 5893usize,
        id: "97473f828079e029",
        pattern: "[^/\\\\,{]\\*\\*|\\*\\*[^/\\\\,}]",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/distlib/util.py#L1430",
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
        index: 838usize,
        id: "5923c4003ecce341",
        pattern: "(?:\"(.+?)\")|([a-z0-9_]+)",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/dialects/sqlite/base.py#L2812",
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
        index: 6393usize,
        id: "9d0a53c3ed05d2fb",
        pattern: "\\((\\D+)\\)|,\\s*(\\D+)",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/distro/_distro.py#L1140",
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
        index: 71usize,
        id: "15a5581a33ab0b00",
        pattern: "\n(?:\\x1b[0-?])|\n(?:\\x1b\\](.*?)\\x1b\\\\)|\n(?:\\x1b([(@-Z\\\\-_]|\\[[0-?]*[ -/]*[@-~]))\n",
        engine: "Python re",
        url: "https://github.com/Textualize/rich/blob/9d8f9a372cc5916fd4781fec207ced7ddac2f08f/rich/ansi.py#L10",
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
        index: 14943usize,
        id: "c98fe16ac8b35791",
        pattern: "\".+?\"|\\S+",
        engine: "Python re",
        url: "https://github.com/vivisect/vivisect/blob/d5062e6f3cc525c9cc844673256233ec55e715c8/envi/cli.py#L35",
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
        index: 15585usize,
        id: "614692acd317dffd",
        pattern: "developer\\s+mode|dan\\s+mode|jailbreak",
        engine: "Python re",
        url: "https://github.com/anjijava16/account_check_agentic_orchestrator/blob/82d048c80f59fd885fe496d41f28aa74b8332b60/app/security/guardrails.py#L29",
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
        index: 15329usize,
        id: "7df15bd7ab7a7e9a",
        pattern: "\\{\\{.*?\\}\\}|\\{%.*?%\\}|\\{#.*?#\\}",
        engine: "Python re",
        url: "https://github.com/Agenticstiger/forge-cli/blob/21af04556ad9a06dae2f7d44f92b7e90edc83929/fluid_build/cli/import_workflow/dbt.py#L1177",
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
        index: 841usize,
        id: "7483c1752f06c77c",
        pattern: "(?:\"[^\"]*[\"\\n]|'[^']*['\\n])",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/terminal/shortcuts/filters.py#L162",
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
        index: 956usize,
        id: "962ce59af4b69255",
        pattern: "(?:\\\"\\\"\\\"[\\s\\S]*\\\"\\\"\\\"|'''[\\s\\S]*''')",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/terminal/shortcuts/filters.py#L160",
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
        index: 15206usize,
        id: "d3a0592bd8a8fb5a",
        pattern: "2\\s*\\+\\s*2|two plus two",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L64",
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
        index: 15256usize,
        id: "fa868afa9c42f9c1",
        pattern: "list.*issues.*(?:nearai|ironclaw)|github.*issues",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L801",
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
        index: 15258usize,
        id: "2248094ce8b39a78",
        pattern: "list.*(?:google|drive).*files|show.*drive",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L816",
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
        index: 266usize,
        id: "41f20b42942155de",
        pattern: "\"(?:\\\\.|[^\\\\\"\\n])*\"|\\'[^\\'\\n]*\\'",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/devscripts/tomlparse.py#L20",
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
    fn setup_native_9acea75c94fa868c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9ACEA75C94FA868C,
        GROUP_NAME,
        "count_python_include_system_site_packages_9acea75c94fa868c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9acea75c94fa868c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9acea75c94fa868c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9acea75c94fa868c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9acea75c94fa868c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9acea75c94fa868c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9acea75c94fa868c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9acea75c94fa868c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9acea75c94fa868c)]
    #[bench::space_run(args = (8usize), setup = setup_native_9acea75c94fa868c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9acea75c94fa868c)]
    #[bench::alternating(args = (10usize), setup = setup_native_9acea75c94fa868c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9acea75c94fa868c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9acea75c94fa868c)]
    fn native_9acea75c94fa868c(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9acea75c94fa868c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9acea75c94fa868c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9ACEA75C94FA868C,
        GROUP_NAME,
        "count_rust_include_system_site_packages_9acea75c94fa868c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9acea75c94fa868c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9acea75c94fa868c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9acea75c94fa868c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9acea75c94fa868c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9acea75c94fa868c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9acea75c94fa868c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9acea75c94fa868c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9acea75c94fa868c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9acea75c94fa868c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9acea75c94fa868c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9acea75c94fa868c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9acea75c94fa868c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9acea75c94fa868c)]
    fn rust_9acea75c94fa868c(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9acea75c94fa868c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9acea75c94fa868c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9ACEA75C94FA868C,
        GROUP_NAME,
        "count_rust_include_system_site_packages_9acea75c94fa868c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9acea75c94fa868c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9acea75c94fa868c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9acea75c94fa868c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9acea75c94fa868c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9acea75c94fa868c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9acea75c94fa868c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9acea75c94fa868c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9acea75c94fa868c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9acea75c94fa868c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9acea75c94fa868c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9acea75c94fa868c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9acea75c94fa868c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9acea75c94fa868c)]
    fn reference_9acea75c94fa868c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9acea75c94fa868c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c1a3766defcc3918(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C1A3766DEFCC3918,
        GROUP_NAME,
        "count_rust_plan_mode_status_show_c1a3766defcc3918"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c1a3766defcc3918)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c1a3766defcc3918)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c1a3766defcc3918)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c1a3766defcc3918)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c1a3766defcc3918)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c1a3766defcc3918)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c1a3766defcc3918)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c1a3766defcc3918)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c1a3766defcc3918)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c1a3766defcc3918)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c1a3766defcc3918)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c1a3766defcc3918)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c1a3766defcc3918)]
    fn rust_c1a3766defcc3918(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c1a3766defcc3918"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c1a3766defcc3918(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C1A3766DEFCC3918,
        GROUP_NAME,
        "count_rust_plan_mode_status_show_c1a3766defcc3918"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c1a3766defcc3918)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c1a3766defcc3918)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c1a3766defcc3918)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c1a3766defcc3918)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c1a3766defcc3918)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c1a3766defcc3918)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c1a3766defcc3918)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c1a3766defcc3918)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c1a3766defcc3918)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c1a3766defcc3918)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c1a3766defcc3918)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c1a3766defcc3918)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c1a3766defcc3918)]
    fn reference_c1a3766defcc3918(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c1a3766defcc3918"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d864b927670a4b51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D864B927670A4B51,
        GROUP_NAME,
        "count_python_u8_u_u_l_d864b927670a4b51"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d864b927670a4b51)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d864b927670a4b51)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d864b927670a4b51)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d864b927670a4b51)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d864b927670a4b51)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d864b927670a4b51)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d864b927670a4b51)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d864b927670a4b51)]
    #[bench::space_run(args = (8usize), setup = setup_native_d864b927670a4b51)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d864b927670a4b51)]
    #[bench::alternating(args = (10usize), setup = setup_native_d864b927670a4b51)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d864b927670a4b51)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d864b927670a4b51)]
    fn native_d864b927670a4b51(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d864b927670a4b51"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d864b927670a4b51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D864B927670A4B51,
        GROUP_NAME,
        "count_rust_u8_u_u_l_d864b927670a4b51"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d864b927670a4b51)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d864b927670a4b51)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d864b927670a4b51)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d864b927670a4b51)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d864b927670a4b51)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d864b927670a4b51)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d864b927670a4b51)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d864b927670a4b51)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d864b927670a4b51)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d864b927670a4b51)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d864b927670a4b51)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d864b927670a4b51)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d864b927670a4b51)]
    fn rust_d864b927670a4b51(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d864b927670a4b51"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d864b927670a4b51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D864B927670A4B51,
        GROUP_NAME,
        "count_rust_u8_u_u_l_d864b927670a4b51"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d864b927670a4b51)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d864b927670a4b51)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d864b927670a4b51)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d864b927670a4b51)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d864b927670a4b51)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d864b927670a4b51)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d864b927670a4b51)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d864b927670a4b51)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d864b927670a4b51)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d864b927670a4b51)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d864b927670a4b51)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d864b927670a4b51)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d864b927670a4b51)]
    fn reference_d864b927670a4b51(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d864b927670a4b51"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b088092acf97788b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B088092ACF97788B,
        GROUP_NAME,
        "count_python_https_www_github_com_b088092acf97788b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b088092acf97788b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b088092acf97788b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b088092acf97788b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b088092acf97788b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b088092acf97788b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b088092acf97788b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b088092acf97788b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b088092acf97788b)]
    #[bench::space_run(args = (8usize), setup = setup_native_b088092acf97788b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b088092acf97788b)]
    #[bench::alternating(args = (10usize), setup = setup_native_b088092acf97788b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b088092acf97788b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b088092acf97788b)]
    fn native_b088092acf97788b(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b088092acf97788b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b088092acf97788b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B088092ACF97788B,
        GROUP_NAME,
        "count_rust_https_www_github_com_b088092acf97788b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b088092acf97788b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b088092acf97788b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b088092acf97788b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b088092acf97788b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b088092acf97788b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b088092acf97788b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b088092acf97788b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b088092acf97788b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b088092acf97788b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b088092acf97788b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b088092acf97788b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b088092acf97788b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b088092acf97788b)]
    fn rust_b088092acf97788b(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b088092acf97788b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b088092acf97788b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B088092ACF97788B,
        GROUP_NAME,
        "count_rust_https_www_github_com_b088092acf97788b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b088092acf97788b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b088092acf97788b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b088092acf97788b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b088092acf97788b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b088092acf97788b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b088092acf97788b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b088092acf97788b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b088092acf97788b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b088092acf97788b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b088092acf97788b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b088092acf97788b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b088092acf97788b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b088092acf97788b)]
    fn reference_b088092acf97788b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b088092acf97788b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b30b801b7b96d7c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B30B801B7B96D7C1,
        GROUP_NAME,
        "count_rust_self_attn_in_proj_b30b801b7b96d7c1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b30b801b7b96d7c1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b30b801b7b96d7c1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b30b801b7b96d7c1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b30b801b7b96d7c1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b30b801b7b96d7c1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b30b801b7b96d7c1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b30b801b7b96d7c1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b30b801b7b96d7c1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b30b801b7b96d7c1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b30b801b7b96d7c1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b30b801b7b96d7c1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b30b801b7b96d7c1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b30b801b7b96d7c1)]
    fn rust_b30b801b7b96d7c1(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b30b801b7b96d7c1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b30b801b7b96d7c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B30B801B7B96D7C1,
        GROUP_NAME,
        "count_rust_self_attn_in_proj_b30b801b7b96d7c1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b30b801b7b96d7c1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b30b801b7b96d7c1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b30b801b7b96d7c1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b30b801b7b96d7c1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b30b801b7b96d7c1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b30b801b7b96d7c1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b30b801b7b96d7c1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b30b801b7b96d7c1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b30b801b7b96d7c1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b30b801b7b96d7c1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b30b801b7b96d7c1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b30b801b7b96d7c1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b30b801b7b96d7c1)]
    fn reference_b30b801b7b96d7c1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b30b801b7b96d7c1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a807610992d5986d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A807610992D5986D,
        GROUP_NAME,
        "count_rust_typing_dict_list_set_a807610992d5986d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a807610992d5986d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a807610992d5986d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a807610992d5986d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a807610992d5986d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a807610992d5986d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a807610992d5986d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a807610992d5986d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a807610992d5986d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a807610992d5986d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a807610992d5986d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a807610992d5986d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a807610992d5986d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a807610992d5986d)]
    fn rust_a807610992d5986d(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a807610992d5986d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a807610992d5986d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A807610992D5986D,
        GROUP_NAME,
        "count_rust_typing_dict_list_set_a807610992d5986d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a807610992d5986d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a807610992d5986d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a807610992d5986d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a807610992d5986d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a807610992d5986d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a807610992d5986d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a807610992d5986d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a807610992d5986d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a807610992d5986d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a807610992d5986d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a807610992d5986d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a807610992d5986d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a807610992d5986d)]
    fn reference_a807610992d5986d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a807610992d5986d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0f8c7b9d01807085(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0F8C7B9D01807085,
        GROUP_NAME,
        "count_python_0_3_0_7_0f8c7b9d01807085"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0f8c7b9d01807085)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0f8c7b9d01807085)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0f8c7b9d01807085)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0f8c7b9d01807085)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0f8c7b9d01807085)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0f8c7b9d01807085)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0f8c7b9d01807085)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0f8c7b9d01807085)]
    #[bench::space_run(args = (8usize), setup = setup_native_0f8c7b9d01807085)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0f8c7b9d01807085)]
    #[bench::alternating(args = (10usize), setup = setup_native_0f8c7b9d01807085)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0f8c7b9d01807085)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0f8c7b9d01807085)]
    fn native_0f8c7b9d01807085(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0f8c7b9d01807085"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0f8c7b9d01807085(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0F8C7B9D01807085,
        GROUP_NAME,
        "count_rust_0_3_0_7_0f8c7b9d01807085"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0f8c7b9d01807085)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0f8c7b9d01807085)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0f8c7b9d01807085)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0f8c7b9d01807085)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0f8c7b9d01807085)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0f8c7b9d01807085)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0f8c7b9d01807085)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0f8c7b9d01807085)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0f8c7b9d01807085)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0f8c7b9d01807085)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0f8c7b9d01807085)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0f8c7b9d01807085)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0f8c7b9d01807085)]
    fn rust_0f8c7b9d01807085(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0f8c7b9d01807085"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f8c7b9d01807085(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F8C7B9D01807085,
        GROUP_NAME,
        "count_rust_0_3_0_7_0f8c7b9d01807085"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f8c7b9d01807085)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f8c7b9d01807085)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f8c7b9d01807085)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f8c7b9d01807085)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f8c7b9d01807085)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f8c7b9d01807085)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f8c7b9d01807085)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f8c7b9d01807085)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f8c7b9d01807085)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f8c7b9d01807085)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f8c7b9d01807085)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f8c7b9d01807085)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f8c7b9d01807085)]
    fn reference_0f8c7b9d01807085(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f8c7b9d01807085"
        );
        std::hint::black_box(result)
    }
    fn setup_native_252a0643793a55b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_252A0643793A55B1,
        GROUP_NAME,
        "count_python_sx_object_class_brightcoveex_252a0643793a55b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_252a0643793a55b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_252a0643793a55b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_252a0643793a55b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_252a0643793a55b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_252a0643793a55b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_252a0643793a55b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_252a0643793a55b1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_252a0643793a55b1)]
    #[bench::space_run(args = (8usize), setup = setup_native_252a0643793a55b1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_252a0643793a55b1)]
    #[bench::alternating(args = (10usize), setup = setup_native_252a0643793a55b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_252a0643793a55b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_252a0643793a55b1)]
    fn native_252a0643793a55b1(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_252a0643793a55b1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_252a0643793a55b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_252A0643793A55B1,
        GROUP_NAME,
        "count_rust_sx_object_class_brightcoveex_252a0643793a55b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_252a0643793a55b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_252a0643793a55b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_252a0643793a55b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_252a0643793a55b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_252a0643793a55b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_252a0643793a55b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_252a0643793a55b1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_252a0643793a55b1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_252a0643793a55b1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_252a0643793a55b1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_252a0643793a55b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_252a0643793a55b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_252a0643793a55b1)]
    fn rust_252a0643793a55b1(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_252a0643793a55b1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_252a0643793a55b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_252A0643793A55B1,
        GROUP_NAME,
        "count_rust_sx_object_class_brightcoveex_252a0643793a55b1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_252a0643793a55b1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_252a0643793a55b1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_252a0643793a55b1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_252a0643793a55b1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_252a0643793a55b1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_252a0643793a55b1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_252a0643793a55b1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_252a0643793a55b1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_252a0643793a55b1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_252a0643793a55b1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_252a0643793a55b1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_252a0643793a55b1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_252a0643793a55b1)]
    fn reference_252a0643793a55b1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_252a0643793a55b1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_49768791cf8b7e6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_49768791CF8B7E6E,
        GROUP_NAME,
        "count_rust_0_9_xx_0_49768791cf8b7e6e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_49768791cf8b7e6e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_49768791cf8b7e6e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_49768791cf8b7e6e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_49768791cf8b7e6e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_49768791cf8b7e6e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_49768791cf8b7e6e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_49768791cf8b7e6e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_49768791cf8b7e6e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_49768791cf8b7e6e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_49768791cf8b7e6e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_49768791cf8b7e6e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_49768791cf8b7e6e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_49768791cf8b7e6e)]
    fn rust_49768791cf8b7e6e(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_49768791cf8b7e6e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_49768791cf8b7e6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_49768791CF8B7E6E,
        GROUP_NAME,
        "count_rust_0_9_xx_0_49768791cf8b7e6e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_49768791cf8b7e6e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_49768791cf8b7e6e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_49768791cf8b7e6e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_49768791cf8b7e6e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_49768791cf8b7e6e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_49768791cf8b7e6e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_49768791cf8b7e6e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_49768791cf8b7e6e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_49768791cf8b7e6e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_49768791cf8b7e6e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_49768791cf8b7e6e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_49768791cf8b7e6e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_49768791cf8b7e6e)]
    fn reference_49768791cf8b7e6e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_49768791cf8b7e6e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7591a862a7fec570(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7591A862A7FEC570,
        GROUP_NAME,
        "count_rust_a_za_z_i_7591a862a7fec570"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7591a862a7fec570)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7591a862a7fec570)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7591a862a7fec570)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7591a862a7fec570)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7591a862a7fec570)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7591a862a7fec570)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7591a862a7fec570)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7591a862a7fec570)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7591a862a7fec570)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7591a862a7fec570)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7591a862a7fec570)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7591a862a7fec570)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7591a862a7fec570)]
    fn rust_7591a862a7fec570(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7591a862a7fec570"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7591a862a7fec570(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7591A862A7FEC570,
        GROUP_NAME,
        "count_rust_a_za_z_i_7591a862a7fec570"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7591a862a7fec570)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7591a862a7fec570)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7591a862a7fec570)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7591a862a7fec570)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7591a862a7fec570)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7591a862a7fec570)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7591a862a7fec570)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7591a862a7fec570)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7591a862a7fec570)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7591a862a7fec570)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7591a862a7fec570)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7591a862a7fec570)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7591a862a7fec570)]
    fn reference_7591a862a7fec570(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7591a862a7fec570"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5382fb3b6e4c6602(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5382FB3B6E4C6602,
        GROUP_NAME,
        "count_python_a_za_z_s_5382fb3b6e4c6602"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5382fb3b6e4c6602)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5382fb3b6e4c6602)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5382fb3b6e4c6602)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5382fb3b6e4c6602)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5382fb3b6e4c6602)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5382fb3b6e4c6602)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5382fb3b6e4c6602)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5382fb3b6e4c6602)]
    #[bench::space_run(args = (8usize), setup = setup_native_5382fb3b6e4c6602)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5382fb3b6e4c6602)]
    #[bench::alternating(args = (10usize), setup = setup_native_5382fb3b6e4c6602)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5382fb3b6e4c6602)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5382fb3b6e4c6602)]
    fn native_5382fb3b6e4c6602(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5382fb3b6e4c6602"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5382fb3b6e4c6602(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5382FB3B6E4C6602,
        GROUP_NAME,
        "count_rust_a_za_z_s_5382fb3b6e4c6602"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5382fb3b6e4c6602)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5382fb3b6e4c6602)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5382fb3b6e4c6602)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5382fb3b6e4c6602)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5382fb3b6e4c6602)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5382fb3b6e4c6602)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5382fb3b6e4c6602)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5382fb3b6e4c6602)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5382fb3b6e4c6602)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5382fb3b6e4c6602)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5382fb3b6e4c6602)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5382fb3b6e4c6602)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5382fb3b6e4c6602)]
    fn rust_5382fb3b6e4c6602(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5382fb3b6e4c6602"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5382fb3b6e4c6602(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5382FB3B6E4C6602,
        GROUP_NAME,
        "count_rust_a_za_z_s_5382fb3b6e4c6602"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5382fb3b6e4c6602)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5382fb3b6e4c6602)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5382fb3b6e4c6602)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5382fb3b6e4c6602)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5382fb3b6e4c6602)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5382fb3b6e4c6602)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5382fb3b6e4c6602)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5382fb3b6e4c6602)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5382fb3b6e4c6602)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5382fb3b6e4c6602)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5382fb3b6e4c6602)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5382fb3b6e4c6602)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5382fb3b6e4c6602)]
    fn reference_5382fb3b6e4c6602(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5382fb3b6e4c6602"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d34636f1acaca115(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D34636F1ACACA115,
        GROUP_NAME,
        "count_python_fix_add_s_extractors_d34636f1acaca115"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d34636f1acaca115)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d34636f1acaca115)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d34636f1acaca115)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d34636f1acaca115)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d34636f1acaca115)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d34636f1acaca115)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d34636f1acaca115)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d34636f1acaca115)]
    #[bench::space_run(args = (8usize), setup = setup_native_d34636f1acaca115)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d34636f1acaca115)]
    #[bench::alternating(args = (10usize), setup = setup_native_d34636f1acaca115)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d34636f1acaca115)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d34636f1acaca115)]
    fn native_d34636f1acaca115(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d34636f1acaca115"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d34636f1acaca115(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D34636F1ACACA115,
        GROUP_NAME,
        "count_rust_fix_add_s_extractors_d34636f1acaca115"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d34636f1acaca115)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d34636f1acaca115)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d34636f1acaca115)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d34636f1acaca115)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d34636f1acaca115)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d34636f1acaca115)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d34636f1acaca115)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d34636f1acaca115)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d34636f1acaca115)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d34636f1acaca115)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d34636f1acaca115)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d34636f1acaca115)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d34636f1acaca115)]
    fn rust_d34636f1acaca115(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d34636f1acaca115"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d34636f1acaca115(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D34636F1ACACA115,
        GROUP_NAME,
        "count_rust_fix_add_s_extractors_d34636f1acaca115"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d34636f1acaca115)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d34636f1acaca115)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d34636f1acaca115)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d34636f1acaca115)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d34636f1acaca115)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d34636f1acaca115)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d34636f1acaca115)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d34636f1acaca115)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d34636f1acaca115)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d34636f1acaca115)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d34636f1acaca115)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d34636f1acaca115)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d34636f1acaca115)]
    fn reference_d34636f1acaca115(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d34636f1acaca115"
        );
        std::hint::black_box(result)
    }
    fn setup_native_654000d1eef56dc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_654000D1EEF56DC1,
        GROUP_NAME,
        "count_python_unit_serial_serial_number_654000d1eef56dc1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_654000d1eef56dc1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_654000d1eef56dc1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_654000d1eef56dc1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_654000d1eef56dc1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_654000d1eef56dc1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_654000d1eef56dc1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_654000d1eef56dc1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_654000d1eef56dc1)]
    #[bench::space_run(args = (8usize), setup = setup_native_654000d1eef56dc1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_654000d1eef56dc1)]
    #[bench::alternating(args = (10usize), setup = setup_native_654000d1eef56dc1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_654000d1eef56dc1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_654000d1eef56dc1)]
    fn native_654000d1eef56dc1(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_654000d1eef56dc1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_654000d1eef56dc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_654000D1EEF56DC1,
        GROUP_NAME,
        "count_rust_unit_serial_serial_number_654000d1eef56dc1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_654000d1eef56dc1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_654000d1eef56dc1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_654000d1eef56dc1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_654000d1eef56dc1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_654000d1eef56dc1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_654000d1eef56dc1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_654000d1eef56dc1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_654000d1eef56dc1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_654000d1eef56dc1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_654000d1eef56dc1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_654000d1eef56dc1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_654000d1eef56dc1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_654000d1eef56dc1)]
    fn rust_654000d1eef56dc1(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_654000d1eef56dc1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_654000d1eef56dc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_654000D1EEF56DC1,
        GROUP_NAME,
        "count_rust_unit_serial_serial_number_654000d1eef56dc1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_654000d1eef56dc1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_654000d1eef56dc1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_654000d1eef56dc1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_654000d1eef56dc1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_654000d1eef56dc1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_654000d1eef56dc1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_654000d1eef56dc1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_654000d1eef56dc1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_654000d1eef56dc1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_654000d1eef56dc1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_654000d1eef56dc1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_654000d1eef56dc1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_654000d1eef56dc1)]
    fn reference_654000d1eef56dc1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_654000d1eef56dc1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fb131c3bad3e488d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FB131C3BAD3E488D,
        GROUP_NAME,
        "count_python_select_update_delete_insert_fb131c3bad3e488d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fb131c3bad3e488d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fb131c3bad3e488d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fb131c3bad3e488d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fb131c3bad3e488d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fb131c3bad3e488d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fb131c3bad3e488d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fb131c3bad3e488d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fb131c3bad3e488d)]
    #[bench::space_run(args = (8usize), setup = setup_native_fb131c3bad3e488d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fb131c3bad3e488d)]
    #[bench::alternating(args = (10usize), setup = setup_native_fb131c3bad3e488d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fb131c3bad3e488d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fb131c3bad3e488d)]
    fn native_fb131c3bad3e488d(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fb131c3bad3e488d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fb131c3bad3e488d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FB131C3BAD3E488D,
        GROUP_NAME,
        "count_rust_select_update_delete_insert_fb131c3bad3e488d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fb131c3bad3e488d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fb131c3bad3e488d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fb131c3bad3e488d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fb131c3bad3e488d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fb131c3bad3e488d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fb131c3bad3e488d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fb131c3bad3e488d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fb131c3bad3e488d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fb131c3bad3e488d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fb131c3bad3e488d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fb131c3bad3e488d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fb131c3bad3e488d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fb131c3bad3e488d)]
    fn rust_fb131c3bad3e488d(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fb131c3bad3e488d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fb131c3bad3e488d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FB131C3BAD3E488D,
        GROUP_NAME,
        "count_rust_select_update_delete_insert_fb131c3bad3e488d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fb131c3bad3e488d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fb131c3bad3e488d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fb131c3bad3e488d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fb131c3bad3e488d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fb131c3bad3e488d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fb131c3bad3e488d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fb131c3bad3e488d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fb131c3bad3e488d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fb131c3bad3e488d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fb131c3bad3e488d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fb131c3bad3e488d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fb131c3bad3e488d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fb131c3bad3e488d)]
    fn reference_fb131c3bad3e488d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fb131c3bad3e488d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8170d60098cff2b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8170D60098CFF2B1,
        GROUP_NAME,
        "count_python_pattern_8170d60098cff2b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8170d60098cff2b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8170d60098cff2b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8170d60098cff2b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8170d60098cff2b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8170d60098cff2b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8170d60098cff2b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8170d60098cff2b1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8170d60098cff2b1)]
    #[bench::space_run(args = (8usize), setup = setup_native_8170d60098cff2b1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8170d60098cff2b1)]
    #[bench::alternating(args = (10usize), setup = setup_native_8170d60098cff2b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8170d60098cff2b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8170d60098cff2b1)]
    fn native_8170d60098cff2b1(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8170d60098cff2b1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8170d60098cff2b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8170D60098CFF2B1,
        GROUP_NAME,
        "count_rust_pattern_8170d60098cff2b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8170d60098cff2b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8170d60098cff2b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8170d60098cff2b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8170d60098cff2b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8170d60098cff2b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8170d60098cff2b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8170d60098cff2b1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8170d60098cff2b1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8170d60098cff2b1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8170d60098cff2b1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8170d60098cff2b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8170d60098cff2b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8170d60098cff2b1)]
    fn rust_8170d60098cff2b1(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8170d60098cff2b1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8170d60098cff2b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8170D60098CFF2B1,
        GROUP_NAME,
        "count_rust_pattern_8170d60098cff2b1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8170d60098cff2b1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8170d60098cff2b1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8170d60098cff2b1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8170d60098cff2b1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8170d60098cff2b1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8170d60098cff2b1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8170d60098cff2b1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8170d60098cff2b1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8170d60098cff2b1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8170d60098cff2b1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8170d60098cff2b1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8170d60098cff2b1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8170d60098cff2b1)]
    fn reference_8170d60098cff2b1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8170d60098cff2b1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_034c6673dbcf1eed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_034C6673DBCF1EED,
        GROUP_NAME,
        "count_python_s_s_s_034c6673dbcf1eed"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_034c6673dbcf1eed)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_034c6673dbcf1eed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_034c6673dbcf1eed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_034c6673dbcf1eed)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_034c6673dbcf1eed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_034c6673dbcf1eed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_034c6673dbcf1eed)]
    #[bench::zero_run(args = (7usize), setup = setup_native_034c6673dbcf1eed)]
    #[bench::space_run(args = (8usize), setup = setup_native_034c6673dbcf1eed)]
    #[bench::newline_run(args = (9usize), setup = setup_native_034c6673dbcf1eed)]
    #[bench::alternating(args = (10usize), setup = setup_native_034c6673dbcf1eed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_034c6673dbcf1eed)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_034c6673dbcf1eed)]
    fn native_034c6673dbcf1eed(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_034c6673dbcf1eed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_034c6673dbcf1eed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_034C6673DBCF1EED, GROUP_NAME, "count_rust_s_s_s_034c6673dbcf1eed")]
    #[bench::empty(args = (0usize), setup = setup_rust_034c6673dbcf1eed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_034c6673dbcf1eed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_034c6673dbcf1eed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_034c6673dbcf1eed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_034c6673dbcf1eed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_034c6673dbcf1eed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_034c6673dbcf1eed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_034c6673dbcf1eed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_034c6673dbcf1eed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_034c6673dbcf1eed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_034c6673dbcf1eed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_034c6673dbcf1eed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_034c6673dbcf1eed)]
    fn rust_034c6673dbcf1eed(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_034c6673dbcf1eed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_034c6673dbcf1eed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_034C6673DBCF1EED,
        GROUP_NAME,
        "count_rust_s_s_s_034c6673dbcf1eed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_034c6673dbcf1eed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_034c6673dbcf1eed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_034c6673dbcf1eed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_034c6673dbcf1eed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_034c6673dbcf1eed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_034c6673dbcf1eed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_034c6673dbcf1eed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_034c6673dbcf1eed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_034c6673dbcf1eed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_034c6673dbcf1eed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_034c6673dbcf1eed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_034c6673dbcf1eed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_034c6673dbcf1eed)]
    fn reference_034c6673dbcf1eed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_034c6673dbcf1eed"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0aca14f11e057d05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0ACA14F11E057D05,
        GROUP_NAME,
        "count_python_p_ticket1_d_backport_0aca14f11e057d05"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0aca14f11e057d05)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0aca14f11e057d05)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0aca14f11e057d05)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0aca14f11e057d05)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0aca14f11e057d05)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0aca14f11e057d05)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0aca14f11e057d05)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0aca14f11e057d05)]
    #[bench::space_run(args = (8usize), setup = setup_native_0aca14f11e057d05)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0aca14f11e057d05)]
    #[bench::alternating(args = (10usize), setup = setup_native_0aca14f11e057d05)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0aca14f11e057d05)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0aca14f11e057d05)]
    fn native_0aca14f11e057d05(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0aca14f11e057d05"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0aca14f11e057d05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0ACA14F11E057D05,
        GROUP_NAME,
        "count_rust_p_ticket1_d_backport_0aca14f11e057d05"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0aca14f11e057d05)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0aca14f11e057d05)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0aca14f11e057d05)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0aca14f11e057d05)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0aca14f11e057d05)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0aca14f11e057d05)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0aca14f11e057d05)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0aca14f11e057d05)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0aca14f11e057d05)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0aca14f11e057d05)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0aca14f11e057d05)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0aca14f11e057d05)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0aca14f11e057d05)]
    fn rust_0aca14f11e057d05(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0aca14f11e057d05"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0aca14f11e057d05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0ACA14F11E057D05,
        GROUP_NAME,
        "count_rust_p_ticket1_d_backport_0aca14f11e057d05"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0aca14f11e057d05)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0aca14f11e057d05)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0aca14f11e057d05)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0aca14f11e057d05)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0aca14f11e057d05)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0aca14f11e057d05)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0aca14f11e057d05)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0aca14f11e057d05)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0aca14f11e057d05)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0aca14f11e057d05)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0aca14f11e057d05)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0aca14f11e057d05)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0aca14f11e057d05)]
    fn reference_0aca14f11e057d05(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0aca14f11e057d05"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bdd717d6b1fae0ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BDD717D6B1FAE0EA, GROUP_NAME, "count_rust_d_d_d_bdd717d6b1fae0ea")]
    #[bench::empty(args = (0usize), setup = setup_rust_bdd717d6b1fae0ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bdd717d6b1fae0ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bdd717d6b1fae0ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bdd717d6b1fae0ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bdd717d6b1fae0ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bdd717d6b1fae0ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bdd717d6b1fae0ea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bdd717d6b1fae0ea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bdd717d6b1fae0ea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bdd717d6b1fae0ea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bdd717d6b1fae0ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bdd717d6b1fae0ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bdd717d6b1fae0ea)]
    fn rust_bdd717d6b1fae0ea(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bdd717d6b1fae0ea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bdd717d6b1fae0ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BDD717D6B1FAE0EA,
        GROUP_NAME,
        "count_rust_d_d_d_bdd717d6b1fae0ea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bdd717d6b1fae0ea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bdd717d6b1fae0ea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bdd717d6b1fae0ea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bdd717d6b1fae0ea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bdd717d6b1fae0ea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bdd717d6b1fae0ea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bdd717d6b1fae0ea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bdd717d6b1fae0ea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bdd717d6b1fae0ea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bdd717d6b1fae0ea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bdd717d6b1fae0ea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bdd717d6b1fae0ea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bdd717d6b1fae0ea)]
    fn reference_bdd717d6b1fae0ea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bdd717d6b1fae0ea"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dfff20b0476db354(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DFFF20B0476DB354,
        GROUP_NAME,
        "count_python_s_s_dfff20b0476db354"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dfff20b0476db354)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dfff20b0476db354)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dfff20b0476db354)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dfff20b0476db354)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dfff20b0476db354)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dfff20b0476db354)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dfff20b0476db354)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dfff20b0476db354)]
    #[bench::space_run(args = (8usize), setup = setup_native_dfff20b0476db354)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dfff20b0476db354)]
    #[bench::alternating(args = (10usize), setup = setup_native_dfff20b0476db354)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dfff20b0476db354)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dfff20b0476db354)]
    fn native_dfff20b0476db354(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dfff20b0476db354"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dfff20b0476db354(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DFFF20B0476DB354, GROUP_NAME, "count_rust_s_s_dfff20b0476db354")]
    #[bench::empty(args = (0usize), setup = setup_rust_dfff20b0476db354)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dfff20b0476db354)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dfff20b0476db354)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dfff20b0476db354)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dfff20b0476db354)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dfff20b0476db354)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dfff20b0476db354)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dfff20b0476db354)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dfff20b0476db354)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dfff20b0476db354)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dfff20b0476db354)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dfff20b0476db354)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dfff20b0476db354)]
    fn rust_dfff20b0476db354(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dfff20b0476db354"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dfff20b0476db354(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DFFF20B0476DB354,
        GROUP_NAME,
        "count_rust_s_s_dfff20b0476db354"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dfff20b0476db354)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dfff20b0476db354)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dfff20b0476db354)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dfff20b0476db354)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dfff20b0476db354)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dfff20b0476db354)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dfff20b0476db354)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dfff20b0476db354)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dfff20b0476db354)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dfff20b0476db354)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dfff20b0476db354)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dfff20b0476db354)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dfff20b0476db354)]
    fn reference_dfff20b0476db354(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dfff20b0476db354"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_97473f828079e029(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_97473F828079E029,
        GROUP_NAME,
        "count_rust_pattern_97473f828079e029"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_97473f828079e029)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_97473f828079e029)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_97473f828079e029)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_97473f828079e029)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_97473f828079e029)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_97473f828079e029)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_97473f828079e029)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_97473f828079e029)]
    #[bench::space_run(args = (8usize), setup = setup_rust_97473f828079e029)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_97473f828079e029)]
    #[bench::alternating(args = (10usize), setup = setup_rust_97473f828079e029)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_97473f828079e029)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_97473f828079e029)]
    fn rust_97473f828079e029(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_97473f828079e029"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_97473f828079e029(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_97473F828079E029,
        GROUP_NAME,
        "count_rust_pattern_97473f828079e029"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_97473f828079e029)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_97473f828079e029)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_97473f828079e029)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_97473f828079e029)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_97473f828079e029)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_97473f828079e029)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_97473f828079e029)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_97473f828079e029)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_97473f828079e029)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_97473f828079e029)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_97473f828079e029)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_97473f828079e029)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_97473f828079e029)]
    fn reference_97473f828079e029(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_97473f828079e029"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5923c4003ecce341(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5923C4003ECCE341,
        GROUP_NAME,
        "count_python_a_z0_9_5923c4003ecce341"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5923c4003ecce341)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5923c4003ecce341)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5923c4003ecce341)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5923c4003ecce341)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5923c4003ecce341)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5923c4003ecce341)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5923c4003ecce341)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5923c4003ecce341)]
    #[bench::space_run(args = (8usize), setup = setup_native_5923c4003ecce341)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5923c4003ecce341)]
    #[bench::alternating(args = (10usize), setup = setup_native_5923c4003ecce341)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5923c4003ecce341)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5923c4003ecce341)]
    fn native_5923c4003ecce341(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5923c4003ecce341"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5923c4003ecce341(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5923C4003ECCE341,
        GROUP_NAME,
        "count_rust_a_z0_9_5923c4003ecce341"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5923c4003ecce341)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5923c4003ecce341)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5923c4003ecce341)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5923c4003ecce341)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5923c4003ecce341)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5923c4003ecce341)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5923c4003ecce341)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5923c4003ecce341)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5923c4003ecce341)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5923c4003ecce341)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5923c4003ecce341)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5923c4003ecce341)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5923c4003ecce341)]
    fn rust_5923c4003ecce341(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5923c4003ecce341"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5923c4003ecce341(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5923C4003ECCE341,
        GROUP_NAME,
        "count_rust_a_z0_9_5923c4003ecce341"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5923c4003ecce341)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5923c4003ecce341)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5923c4003ecce341)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5923c4003ecce341)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5923c4003ecce341)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5923c4003ecce341)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5923c4003ecce341)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5923c4003ecce341)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5923c4003ecce341)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5923c4003ecce341)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5923c4003ecce341)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5923c4003ecce341)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5923c4003ecce341)]
    fn reference_5923c4003ecce341(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5923c4003ecce341"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9d0a53c3ed05d2fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9D0A53C3ED05D2FB,
        GROUP_NAME,
        "count_python_d_s_d_9d0a53c3ed05d2fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9d0a53c3ed05d2fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9d0a53c3ed05d2fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9d0a53c3ed05d2fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9d0a53c3ed05d2fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9d0a53c3ed05d2fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9d0a53c3ed05d2fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9d0a53c3ed05d2fb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9d0a53c3ed05d2fb)]
    #[bench::space_run(args = (8usize), setup = setup_native_9d0a53c3ed05d2fb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9d0a53c3ed05d2fb)]
    #[bench::alternating(args = (10usize), setup = setup_native_9d0a53c3ed05d2fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9d0a53c3ed05d2fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9d0a53c3ed05d2fb)]
    fn native_9d0a53c3ed05d2fb(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9d0a53c3ed05d2fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9d0a53c3ed05d2fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9D0A53C3ED05D2FB, GROUP_NAME, "count_rust_d_s_d_9d0a53c3ed05d2fb")]
    #[bench::empty(args = (0usize), setup = setup_rust_9d0a53c3ed05d2fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9d0a53c3ed05d2fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9d0a53c3ed05d2fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9d0a53c3ed05d2fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9d0a53c3ed05d2fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9d0a53c3ed05d2fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9d0a53c3ed05d2fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9d0a53c3ed05d2fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9d0a53c3ed05d2fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9d0a53c3ed05d2fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9d0a53c3ed05d2fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9d0a53c3ed05d2fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9d0a53c3ed05d2fb)]
    fn rust_9d0a53c3ed05d2fb(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9d0a53c3ed05d2fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9d0a53c3ed05d2fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9D0A53C3ED05D2FB,
        GROUP_NAME,
        "count_rust_d_s_d_9d0a53c3ed05d2fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9d0a53c3ed05d2fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9d0a53c3ed05d2fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9d0a53c3ed05d2fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9d0a53c3ed05d2fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9d0a53c3ed05d2fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9d0a53c3ed05d2fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9d0a53c3ed05d2fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9d0a53c3ed05d2fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9d0a53c3ed05d2fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9d0a53c3ed05d2fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9d0a53c3ed05d2fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9d0a53c3ed05d2fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9d0a53c3ed05d2fb)]
    fn reference_9d0a53c3ed05d2fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9d0a53c3ed05d2fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_15a5581a33ab0b00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_15A5581A33AB0B00,
        GROUP_NAME,
        "count_rust_x1b_0_x1b_x1b_15a5581a33ab0b00"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_15a5581a33ab0b00)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_15a5581a33ab0b00)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_15a5581a33ab0b00)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_15a5581a33ab0b00)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_15a5581a33ab0b00)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_15a5581a33ab0b00)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_15a5581a33ab0b00)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_15a5581a33ab0b00)]
    #[bench::space_run(args = (8usize), setup = setup_rust_15a5581a33ab0b00)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_15a5581a33ab0b00)]
    #[bench::alternating(args = (10usize), setup = setup_rust_15a5581a33ab0b00)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_15a5581a33ab0b00)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_15a5581a33ab0b00)]
    fn rust_15a5581a33ab0b00(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_15a5581a33ab0b00"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_15a5581a33ab0b00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_15A5581A33AB0B00,
        GROUP_NAME,
        "count_rust_x1b_0_x1b_x1b_15a5581a33ab0b00"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_15a5581a33ab0b00)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_15a5581a33ab0b00)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_15a5581a33ab0b00)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_15a5581a33ab0b00)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_15a5581a33ab0b00)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_15a5581a33ab0b00)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_15a5581a33ab0b00)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_15a5581a33ab0b00)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_15a5581a33ab0b00)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_15a5581a33ab0b00)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_15a5581a33ab0b00)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_15a5581a33ab0b00)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_15a5581a33ab0b00)]
    fn reference_15a5581a33ab0b00(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_15a5581a33ab0b00"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c98fe16ac8b35791(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_C98FE16AC8B35791, GROUP_NAME, "count_python_s_c98fe16ac8b35791")]
    #[bench::empty(args = (0usize), setup = setup_native_c98fe16ac8b35791)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c98fe16ac8b35791)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c98fe16ac8b35791)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c98fe16ac8b35791)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c98fe16ac8b35791)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c98fe16ac8b35791)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c98fe16ac8b35791)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c98fe16ac8b35791)]
    #[bench::space_run(args = (8usize), setup = setup_native_c98fe16ac8b35791)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c98fe16ac8b35791)]
    #[bench::alternating(args = (10usize), setup = setup_native_c98fe16ac8b35791)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c98fe16ac8b35791)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c98fe16ac8b35791)]
    fn native_c98fe16ac8b35791(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c98fe16ac8b35791"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c98fe16ac8b35791(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C98FE16AC8B35791, GROUP_NAME, "count_rust_s_c98fe16ac8b35791")]
    #[bench::empty(args = (0usize), setup = setup_rust_c98fe16ac8b35791)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c98fe16ac8b35791)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c98fe16ac8b35791)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c98fe16ac8b35791)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c98fe16ac8b35791)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c98fe16ac8b35791)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c98fe16ac8b35791)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c98fe16ac8b35791)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c98fe16ac8b35791)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c98fe16ac8b35791)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c98fe16ac8b35791)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c98fe16ac8b35791)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c98fe16ac8b35791)]
    fn rust_c98fe16ac8b35791(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c98fe16ac8b35791"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c98fe16ac8b35791(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C98FE16AC8B35791,
        GROUP_NAME,
        "count_rust_s_c98fe16ac8b35791"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c98fe16ac8b35791)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c98fe16ac8b35791)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c98fe16ac8b35791)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c98fe16ac8b35791)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c98fe16ac8b35791)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c98fe16ac8b35791)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c98fe16ac8b35791)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c98fe16ac8b35791)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c98fe16ac8b35791)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c98fe16ac8b35791)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c98fe16ac8b35791)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c98fe16ac8b35791)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c98fe16ac8b35791)]
    fn reference_c98fe16ac8b35791(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c98fe16ac8b35791"
        );
        std::hint::black_box(result)
    }
    fn setup_native_614692acd317dffd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_614692ACD317DFFD,
        GROUP_NAME,
        "count_python_developer_s_mode_dan_614692acd317dffd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_614692acd317dffd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_614692acd317dffd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_614692acd317dffd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_614692acd317dffd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_614692acd317dffd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_614692acd317dffd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_614692acd317dffd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_614692acd317dffd)]
    #[bench::space_run(args = (8usize), setup = setup_native_614692acd317dffd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_614692acd317dffd)]
    #[bench::alternating(args = (10usize), setup = setup_native_614692acd317dffd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_614692acd317dffd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_614692acd317dffd)]
    fn native_614692acd317dffd(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_614692acd317dffd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_614692acd317dffd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_614692ACD317DFFD,
        GROUP_NAME,
        "count_rust_developer_s_mode_dan_614692acd317dffd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_614692acd317dffd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_614692acd317dffd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_614692acd317dffd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_614692acd317dffd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_614692acd317dffd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_614692acd317dffd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_614692acd317dffd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_614692acd317dffd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_614692acd317dffd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_614692acd317dffd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_614692acd317dffd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_614692acd317dffd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_614692acd317dffd)]
    fn rust_614692acd317dffd(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_614692acd317dffd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_614692acd317dffd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_614692ACD317DFFD,
        GROUP_NAME,
        "count_rust_developer_s_mode_dan_614692acd317dffd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_614692acd317dffd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_614692acd317dffd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_614692acd317dffd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_614692acd317dffd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_614692acd317dffd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_614692acd317dffd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_614692acd317dffd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_614692acd317dffd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_614692acd317dffd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_614692acd317dffd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_614692acd317dffd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_614692acd317dffd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_614692acd317dffd)]
    fn reference_614692acd317dffd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_614692acd317dffd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7df15bd7ab7a7e9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7DF15BD7AB7A7E9A,
        GROUP_NAME,
        "count_rust_pattern_7df15bd7ab7a7e9a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7df15bd7ab7a7e9a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7df15bd7ab7a7e9a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7df15bd7ab7a7e9a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7df15bd7ab7a7e9a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7df15bd7ab7a7e9a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7df15bd7ab7a7e9a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7df15bd7ab7a7e9a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7df15bd7ab7a7e9a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7df15bd7ab7a7e9a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7df15bd7ab7a7e9a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7df15bd7ab7a7e9a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7df15bd7ab7a7e9a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7df15bd7ab7a7e9a)]
    fn rust_7df15bd7ab7a7e9a(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7df15bd7ab7a7e9a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7df15bd7ab7a7e9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7DF15BD7AB7A7E9A,
        GROUP_NAME,
        "count_rust_pattern_7df15bd7ab7a7e9a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7df15bd7ab7a7e9a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7df15bd7ab7a7e9a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7df15bd7ab7a7e9a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7df15bd7ab7a7e9a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7df15bd7ab7a7e9a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7df15bd7ab7a7e9a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7df15bd7ab7a7e9a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7df15bd7ab7a7e9a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7df15bd7ab7a7e9a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7df15bd7ab7a7e9a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7df15bd7ab7a7e9a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7df15bd7ab7a7e9a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7df15bd7ab7a7e9a)]
    fn reference_7df15bd7ab7a7e9a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7df15bd7ab7a7e9a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7483c1752f06c77c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7483C1752F06C77C, GROUP_NAME, "count_rust_n_n_7483c1752f06c77c")]
    #[bench::empty(args = (0usize), setup = setup_rust_7483c1752f06c77c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7483c1752f06c77c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7483c1752f06c77c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7483c1752f06c77c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7483c1752f06c77c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7483c1752f06c77c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7483c1752f06c77c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7483c1752f06c77c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7483c1752f06c77c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7483c1752f06c77c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7483c1752f06c77c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7483c1752f06c77c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7483c1752f06c77c)]
    fn rust_7483c1752f06c77c(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7483c1752f06c77c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7483c1752f06c77c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7483C1752F06C77C,
        GROUP_NAME,
        "count_rust_n_n_7483c1752f06c77c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7483c1752f06c77c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7483c1752f06c77c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7483c1752f06c77c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7483c1752f06c77c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7483c1752f06c77c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7483c1752f06c77c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7483c1752f06c77c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7483c1752f06c77c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7483c1752f06c77c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7483c1752f06c77c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7483c1752f06c77c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7483c1752f06c77c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7483c1752f06c77c)]
    fn reference_7483c1752f06c77c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7483c1752f06c77c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_962ce59af4b69255(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_962CE59AF4B69255,
        GROUP_NAME,
        "count_rust_s_s_s_s_962ce59af4b69255"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_962ce59af4b69255)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_962ce59af4b69255)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_962ce59af4b69255)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_962ce59af4b69255)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_962ce59af4b69255)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_962ce59af4b69255)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_962ce59af4b69255)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_962ce59af4b69255)]
    #[bench::space_run(args = (8usize), setup = setup_rust_962ce59af4b69255)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_962ce59af4b69255)]
    #[bench::alternating(args = (10usize), setup = setup_rust_962ce59af4b69255)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_962ce59af4b69255)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_962ce59af4b69255)]
    fn rust_962ce59af4b69255(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_962ce59af4b69255"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_962ce59af4b69255(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_962CE59AF4B69255,
        GROUP_NAME,
        "count_rust_s_s_s_s_962ce59af4b69255"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_962ce59af4b69255)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_962ce59af4b69255)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_962ce59af4b69255)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_962ce59af4b69255)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_962ce59af4b69255)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_962ce59af4b69255)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_962ce59af4b69255)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_962ce59af4b69255)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_962ce59af4b69255)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_962ce59af4b69255)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_962ce59af4b69255)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_962ce59af4b69255)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_962ce59af4b69255)]
    fn reference_962ce59af4b69255(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_962ce59af4b69255"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d3a0592bd8a8fb5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D3A0592BD8A8FB5A,
        GROUP_NAME,
        "count_python_2_s_s_2_d3a0592bd8a8fb5a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d3a0592bd8a8fb5a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d3a0592bd8a8fb5a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d3a0592bd8a8fb5a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d3a0592bd8a8fb5a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d3a0592bd8a8fb5a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d3a0592bd8a8fb5a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d3a0592bd8a8fb5a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d3a0592bd8a8fb5a)]
    #[bench::space_run(args = (8usize), setup = setup_native_d3a0592bd8a8fb5a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d3a0592bd8a8fb5a)]
    #[bench::alternating(args = (10usize), setup = setup_native_d3a0592bd8a8fb5a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d3a0592bd8a8fb5a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d3a0592bd8a8fb5a)]
    fn native_d3a0592bd8a8fb5a(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d3a0592bd8a8fb5a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d3a0592bd8a8fb5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D3A0592BD8A8FB5A,
        GROUP_NAME,
        "count_rust_2_s_s_2_d3a0592bd8a8fb5a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d3a0592bd8a8fb5a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d3a0592bd8a8fb5a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d3a0592bd8a8fb5a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d3a0592bd8a8fb5a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d3a0592bd8a8fb5a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d3a0592bd8a8fb5a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d3a0592bd8a8fb5a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d3a0592bd8a8fb5a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d3a0592bd8a8fb5a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d3a0592bd8a8fb5a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d3a0592bd8a8fb5a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d3a0592bd8a8fb5a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d3a0592bd8a8fb5a)]
    fn rust_d3a0592bd8a8fb5a(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d3a0592bd8a8fb5a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d3a0592bd8a8fb5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D3A0592BD8A8FB5A,
        GROUP_NAME,
        "count_rust_2_s_s_2_d3a0592bd8a8fb5a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d3a0592bd8a8fb5a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d3a0592bd8a8fb5a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d3a0592bd8a8fb5a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d3a0592bd8a8fb5a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d3a0592bd8a8fb5a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d3a0592bd8a8fb5a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d3a0592bd8a8fb5a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d3a0592bd8a8fb5a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d3a0592bd8a8fb5a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d3a0592bd8a8fb5a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d3a0592bd8a8fb5a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d3a0592bd8a8fb5a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d3a0592bd8a8fb5a)]
    fn reference_d3a0592bd8a8fb5a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d3a0592bd8a8fb5a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fa868afa9c42f9c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FA868AFA9C42F9C1,
        GROUP_NAME,
        "count_rust_list_issues_nearai_ironclaw_fa868afa9c42f9c1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fa868afa9c42f9c1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fa868afa9c42f9c1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fa868afa9c42f9c1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fa868afa9c42f9c1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fa868afa9c42f9c1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fa868afa9c42f9c1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fa868afa9c42f9c1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fa868afa9c42f9c1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fa868afa9c42f9c1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fa868afa9c42f9c1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fa868afa9c42f9c1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fa868afa9c42f9c1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fa868afa9c42f9c1)]
    fn rust_fa868afa9c42f9c1(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fa868afa9c42f9c1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fa868afa9c42f9c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FA868AFA9C42F9C1,
        GROUP_NAME,
        "count_rust_list_issues_nearai_ironclaw_fa868afa9c42f9c1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fa868afa9c42f9c1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fa868afa9c42f9c1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fa868afa9c42f9c1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fa868afa9c42f9c1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fa868afa9c42f9c1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fa868afa9c42f9c1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fa868afa9c42f9c1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fa868afa9c42f9c1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fa868afa9c42f9c1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fa868afa9c42f9c1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fa868afa9c42f9c1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fa868afa9c42f9c1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fa868afa9c42f9c1)]
    fn reference_fa868afa9c42f9c1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fa868afa9c42f9c1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2248094ce8b39a78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2248094CE8B39A78,
        GROUP_NAME,
        "count_rust_list_google_drive_files_2248094ce8b39a78"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2248094ce8b39a78)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2248094ce8b39a78)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2248094ce8b39a78)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2248094ce8b39a78)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2248094ce8b39a78)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2248094ce8b39a78)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2248094ce8b39a78)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2248094ce8b39a78)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2248094ce8b39a78)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2248094ce8b39a78)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2248094ce8b39a78)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2248094ce8b39a78)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2248094ce8b39a78)]
    fn rust_2248094ce8b39a78(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2248094ce8b39a78"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2248094ce8b39a78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2248094CE8B39A78,
        GROUP_NAME,
        "count_rust_list_google_drive_files_2248094ce8b39a78"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2248094ce8b39a78)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2248094ce8b39a78)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2248094ce8b39a78)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2248094ce8b39a78)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2248094ce8b39a78)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2248094ce8b39a78)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2248094ce8b39a78)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2248094ce8b39a78)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2248094ce8b39a78)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2248094ce8b39a78)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2248094ce8b39a78)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2248094ce8b39a78)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2248094ce8b39a78)]
    fn reference_2248094ce8b39a78(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2248094ce8b39a78"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_41f20b42942155de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_41F20B42942155DE, GROUP_NAME, "count_rust_n_n_41f20b42942155de")]
    #[bench::empty(args = (0usize), setup = setup_rust_41f20b42942155de)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_41f20b42942155de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_41f20b42942155de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_41f20b42942155de)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_41f20b42942155de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_41f20b42942155de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_41f20b42942155de)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_41f20b42942155de)]
    #[bench::space_run(args = (8usize), setup = setup_rust_41f20b42942155de)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_41f20b42942155de)]
    #[bench::alternating(args = (10usize), setup = setup_rust_41f20b42942155de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_41f20b42942155de)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_41f20b42942155de)]
    fn rust_41f20b42942155de(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_41f20b42942155de"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_41f20b42942155de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_41F20B42942155DE,
        GROUP_NAME,
        "count_rust_n_n_41f20b42942155de"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_41f20b42942155de)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_41f20b42942155de)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_41f20b42942155de)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_41f20b42942155de)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_41f20b42942155de)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_41f20b42942155de)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_41f20b42942155de)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_41f20b42942155de)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_41f20b42942155de)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_41f20b42942155de)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_41f20b42942155de)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_41f20b42942155de)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_41f20b42942155de)]
    fn reference_41f20b42942155de(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_41f20b42942155de"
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
                criterion::BenchmarkId::new(NATIVE_9ACEA75C94FA868C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9acea75c94fa868c(regime);
                    bencher.iter(|| native_9acea75c94fa868c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9ACEA75C94FA868C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9acea75c94fa868c(regime);
                    bencher.iter(|| rust_9acea75c94fa868c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9ACEA75C94FA868C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9acea75c94fa868c(regime);
                    bencher.iter(|| reference_9acea75c94fa868c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C1A3766DEFCC3918.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c1a3766defcc3918(regime);
                    bencher.iter(|| rust_c1a3766defcc3918(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C1A3766DEFCC3918.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c1a3766defcc3918(regime);
                    bencher.iter(|| reference_c1a3766defcc3918(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D864B927670A4B51.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d864b927670a4b51(regime);
                    bencher.iter(|| native_d864b927670a4b51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D864B927670A4B51.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d864b927670a4b51(regime);
                    bencher.iter(|| rust_d864b927670a4b51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D864B927670A4B51.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d864b927670a4b51(regime);
                    bencher.iter(|| reference_d864b927670a4b51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B088092ACF97788B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b088092acf97788b(regime);
                    bencher.iter(|| native_b088092acf97788b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B088092ACF97788B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b088092acf97788b(regime);
                    bencher.iter(|| rust_b088092acf97788b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B088092ACF97788B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b088092acf97788b(regime);
                    bencher.iter(|| reference_b088092acf97788b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B30B801B7B96D7C1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b30b801b7b96d7c1(regime);
                    bencher.iter(|| rust_b30b801b7b96d7c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B30B801B7B96D7C1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b30b801b7b96d7c1(regime);
                    bencher.iter(|| reference_b30b801b7b96d7c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A807610992D5986D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a807610992d5986d(regime);
                    bencher.iter(|| rust_a807610992d5986d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A807610992D5986D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a807610992d5986d(regime);
                    bencher.iter(|| reference_a807610992d5986d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0F8C7B9D01807085.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0f8c7b9d01807085(regime);
                    bencher.iter(|| native_0f8c7b9d01807085(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0F8C7B9D01807085.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0f8c7b9d01807085(regime);
                    bencher.iter(|| rust_0f8c7b9d01807085(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F8C7B9D01807085.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f8c7b9d01807085(regime);
                    bencher.iter(|| reference_0f8c7b9d01807085(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_252A0643793A55B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_252a0643793a55b1(regime);
                    bencher.iter(|| native_252a0643793a55b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_252A0643793A55B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_252a0643793a55b1(regime);
                    bencher.iter(|| rust_252a0643793a55b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_252A0643793A55B1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_252a0643793a55b1(regime);
                    bencher.iter(|| reference_252a0643793a55b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_49768791CF8B7E6E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_49768791cf8b7e6e(regime);
                    bencher.iter(|| rust_49768791cf8b7e6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_49768791CF8B7E6E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_49768791cf8b7e6e(regime);
                    bencher.iter(|| reference_49768791cf8b7e6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7591A862A7FEC570.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7591a862a7fec570(regime);
                    bencher.iter(|| rust_7591a862a7fec570(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7591A862A7FEC570.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7591a862a7fec570(regime);
                    bencher.iter(|| reference_7591a862a7fec570(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5382FB3B6E4C6602.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5382fb3b6e4c6602(regime);
                    bencher.iter(|| native_5382fb3b6e4c6602(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5382FB3B6E4C6602.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5382fb3b6e4c6602(regime);
                    bencher.iter(|| rust_5382fb3b6e4c6602(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5382FB3B6E4C6602.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5382fb3b6e4c6602(regime);
                    bencher.iter(|| reference_5382fb3b6e4c6602(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D34636F1ACACA115.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d34636f1acaca115(regime);
                    bencher.iter(|| native_d34636f1acaca115(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D34636F1ACACA115.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d34636f1acaca115(regime);
                    bencher.iter(|| rust_d34636f1acaca115(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D34636F1ACACA115.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d34636f1acaca115(regime);
                    bencher.iter(|| reference_d34636f1acaca115(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_654000D1EEF56DC1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_654000d1eef56dc1(regime);
                    bencher.iter(|| native_654000d1eef56dc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_654000D1EEF56DC1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_654000d1eef56dc1(regime);
                    bencher.iter(|| rust_654000d1eef56dc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_654000D1EEF56DC1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_654000d1eef56dc1(regime);
                    bencher.iter(|| reference_654000d1eef56dc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FB131C3BAD3E488D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fb131c3bad3e488d(regime);
                    bencher.iter(|| native_fb131c3bad3e488d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FB131C3BAD3E488D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fb131c3bad3e488d(regime);
                    bencher.iter(|| rust_fb131c3bad3e488d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FB131C3BAD3E488D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fb131c3bad3e488d(regime);
                    bencher.iter(|| reference_fb131c3bad3e488d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8170D60098CFF2B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8170d60098cff2b1(regime);
                    bencher.iter(|| native_8170d60098cff2b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8170D60098CFF2B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8170d60098cff2b1(regime);
                    bencher.iter(|| rust_8170d60098cff2b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8170D60098CFF2B1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8170d60098cff2b1(regime);
                    bencher.iter(|| reference_8170d60098cff2b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_034C6673DBCF1EED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_034c6673dbcf1eed(regime);
                    bencher.iter(|| native_034c6673dbcf1eed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_034C6673DBCF1EED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_034c6673dbcf1eed(regime);
                    bencher.iter(|| rust_034c6673dbcf1eed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_034C6673DBCF1EED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_034c6673dbcf1eed(regime);
                    bencher.iter(|| reference_034c6673dbcf1eed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0ACA14F11E057D05.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0aca14f11e057d05(regime);
                    bencher.iter(|| native_0aca14f11e057d05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0ACA14F11E057D05.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0aca14f11e057d05(regime);
                    bencher.iter(|| rust_0aca14f11e057d05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0ACA14F11E057D05.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0aca14f11e057d05(regime);
                    bencher.iter(|| reference_0aca14f11e057d05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BDD717D6B1FAE0EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bdd717d6b1fae0ea(regime);
                    bencher.iter(|| rust_bdd717d6b1fae0ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BDD717D6B1FAE0EA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bdd717d6b1fae0ea(regime);
                    bencher.iter(|| reference_bdd717d6b1fae0ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DFFF20B0476DB354.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dfff20b0476db354(regime);
                    bencher.iter(|| native_dfff20b0476db354(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DFFF20B0476DB354.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dfff20b0476db354(regime);
                    bencher.iter(|| rust_dfff20b0476db354(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DFFF20B0476DB354.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dfff20b0476db354(regime);
                    bencher.iter(|| reference_dfff20b0476db354(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_97473F828079E029.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_97473f828079e029(regime);
                    bencher.iter(|| rust_97473f828079e029(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_97473F828079E029.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_97473f828079e029(regime);
                    bencher.iter(|| reference_97473f828079e029(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5923C4003ECCE341.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5923c4003ecce341(regime);
                    bencher.iter(|| native_5923c4003ecce341(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5923C4003ECCE341.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5923c4003ecce341(regime);
                    bencher.iter(|| rust_5923c4003ecce341(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5923C4003ECCE341.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5923c4003ecce341(regime);
                    bencher.iter(|| reference_5923c4003ecce341(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9D0A53C3ED05D2FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9d0a53c3ed05d2fb(regime);
                    bencher.iter(|| native_9d0a53c3ed05d2fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9D0A53C3ED05D2FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9d0a53c3ed05d2fb(regime);
                    bencher.iter(|| rust_9d0a53c3ed05d2fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9D0A53C3ED05D2FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9d0a53c3ed05d2fb(regime);
                    bencher.iter(|| reference_9d0a53c3ed05d2fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_15A5581A33AB0B00.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_15a5581a33ab0b00(regime);
                    bencher.iter(|| rust_15a5581a33ab0b00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_15A5581A33AB0B00.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_15a5581a33ab0b00(regime);
                    bencher.iter(|| reference_15a5581a33ab0b00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C98FE16AC8B35791.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c98fe16ac8b35791(regime);
                    bencher.iter(|| native_c98fe16ac8b35791(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C98FE16AC8B35791.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c98fe16ac8b35791(regime);
                    bencher.iter(|| rust_c98fe16ac8b35791(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C98FE16AC8B35791.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c98fe16ac8b35791(regime);
                    bencher.iter(|| reference_c98fe16ac8b35791(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_614692ACD317DFFD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_614692acd317dffd(regime);
                    bencher.iter(|| native_614692acd317dffd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_614692ACD317DFFD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_614692acd317dffd(regime);
                    bencher.iter(|| rust_614692acd317dffd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_614692ACD317DFFD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_614692acd317dffd(regime);
                    bencher.iter(|| reference_614692acd317dffd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7DF15BD7AB7A7E9A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7df15bd7ab7a7e9a(regime);
                    bencher.iter(|| rust_7df15bd7ab7a7e9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7DF15BD7AB7A7E9A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7df15bd7ab7a7e9a(regime);
                    bencher.iter(|| reference_7df15bd7ab7a7e9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7483C1752F06C77C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7483c1752f06c77c(regime);
                    bencher.iter(|| rust_7483c1752f06c77c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7483C1752F06C77C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7483c1752f06c77c(regime);
                    bencher.iter(|| reference_7483c1752f06c77c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_962CE59AF4B69255.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_962ce59af4b69255(regime);
                    bencher.iter(|| rust_962ce59af4b69255(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_962CE59AF4B69255.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_962ce59af4b69255(regime);
                    bencher.iter(|| reference_962ce59af4b69255(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D3A0592BD8A8FB5A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d3a0592bd8a8fb5a(regime);
                    bencher.iter(|| native_d3a0592bd8a8fb5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D3A0592BD8A8FB5A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d3a0592bd8a8fb5a(regime);
                    bencher.iter(|| rust_d3a0592bd8a8fb5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D3A0592BD8A8FB5A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d3a0592bd8a8fb5a(regime);
                    bencher.iter(|| reference_d3a0592bd8a8fb5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FA868AFA9C42F9C1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fa868afa9c42f9c1(regime);
                    bencher.iter(|| rust_fa868afa9c42f9c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FA868AFA9C42F9C1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fa868afa9c42f9c1(regime);
                    bencher.iter(|| reference_fa868afa9c42f9c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2248094CE8B39A78.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2248094ce8b39a78(regime);
                    bencher.iter(|| rust_2248094ce8b39a78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2248094CE8B39A78.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2248094ce8b39a78(regime);
                    bencher.iter(|| reference_2248094ce8b39a78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_41F20B42942155DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_41f20b42942155de(regime);
                    bencher.iter(|| rust_41f20b42942155de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_41F20B42942155DE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_41f20b42942155de(regime);
                    bencher.iter(|| reference_41f20b42942155de(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_9ACEA75C94FA868C , RUST_9ACEA75C94FA868C , REFERENCE_9ACEA75C94FA868C , RUST_C1A3766DEFCC3918 , REFERENCE_C1A3766DEFCC3918 , NATIVE_D864B927670A4B51 , RUST_D864B927670A4B51 , REFERENCE_D864B927670A4B51 , NATIVE_B088092ACF97788B , RUST_B088092ACF97788B , REFERENCE_B088092ACF97788B , RUST_B30B801B7B96D7C1 , REFERENCE_B30B801B7B96D7C1 , RUST_A807610992D5986D , REFERENCE_A807610992D5986D , NATIVE_0F8C7B9D01807085 , RUST_0F8C7B9D01807085 , REFERENCE_0F8C7B9D01807085 , NATIVE_252A0643793A55B1 , RUST_252A0643793A55B1 , REFERENCE_252A0643793A55B1 , RUST_49768791CF8B7E6E , REFERENCE_49768791CF8B7E6E , RUST_7591A862A7FEC570 , REFERENCE_7591A862A7FEC570 , NATIVE_5382FB3B6E4C6602 , RUST_5382FB3B6E4C6602 , REFERENCE_5382FB3B6E4C6602 , NATIVE_D34636F1ACACA115 , RUST_D34636F1ACACA115 , REFERENCE_D34636F1ACACA115 , NATIVE_654000D1EEF56DC1 , RUST_654000D1EEF56DC1 , REFERENCE_654000D1EEF56DC1 , NATIVE_FB131C3BAD3E488D , RUST_FB131C3BAD3E488D , REFERENCE_FB131C3BAD3E488D , NATIVE_8170D60098CFF2B1 , RUST_8170D60098CFF2B1 , REFERENCE_8170D60098CFF2B1 , NATIVE_034C6673DBCF1EED , RUST_034C6673DBCF1EED , REFERENCE_034C6673DBCF1EED , NATIVE_0ACA14F11E057D05 , RUST_0ACA14F11E057D05 , REFERENCE_0ACA14F11E057D05 , RUST_BDD717D6B1FAE0EA , REFERENCE_BDD717D6B1FAE0EA , NATIVE_DFFF20B0476DB354 , RUST_DFFF20B0476DB354 , REFERENCE_DFFF20B0476DB354 , RUST_97473F828079E029 , REFERENCE_97473F828079E029 , NATIVE_5923C4003ECCE341 , RUST_5923C4003ECCE341 , REFERENCE_5923C4003ECCE341 , NATIVE_9D0A53C3ED05D2FB , RUST_9D0A53C3ED05D2FB , REFERENCE_9D0A53C3ED05D2FB , RUST_15A5581A33AB0B00 , REFERENCE_15A5581A33AB0B00 , NATIVE_C98FE16AC8B35791 , RUST_C98FE16AC8B35791 , REFERENCE_C98FE16AC8B35791 , NATIVE_614692ACD317DFFD , RUST_614692ACD317DFFD , REFERENCE_614692ACD317DFFD , RUST_7DF15BD7AB7A7E9A , REFERENCE_7DF15BD7AB7A7E9A , RUST_7483C1752F06C77C , REFERENCE_7483C1752F06C77C , RUST_962CE59AF4B69255 , REFERENCE_962CE59AF4B69255 , NATIVE_D3A0592BD8A8FB5A , RUST_D3A0592BD8A8FB5A , REFERENCE_D3A0592BD8A8FB5A , RUST_FA868AFA9C42F9C1 , REFERENCE_FA868AFA9C42F9C1 , RUST_2248094CE8B39A78 , REFERENCE_2248094CE8B39A78 , RUST_41F20B42942155DE , REFERENCE_41F20B42942155DE] , } , } ,);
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
