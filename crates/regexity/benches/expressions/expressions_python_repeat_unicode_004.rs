//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_repeat_unicode_004";
regexity::regex!(
    Native0,
    "(?:model\\.)?layers\\.(?P<bid>\\d+)\\.mlp\\.experts\\.gate_up_proj",
    dialect = Python
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(?:model\\.)?layers\\.(?P<bid>\\d+)\\.mlp\\.experts\\.gate_up_proj",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\d[_\\d]*", dialect = Python);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\d[_\\d]*", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "[^c*]\\s*[^\\s\\d\\t]", dialect = Python);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "[^c*]\\s*[^\\s\\d\\t]", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, ".. \\w+?::", dialect = Python);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, ".. \\w+?::", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "[^\\d]:\\d+", dialect = Python);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "[^\\d]:\\d+", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "&([a-zA-Z][-.a-zA-Z0-9]*)[^a-zA-Z0-9]",
    dialect = Python
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "&([a-zA-Z][-.a-zA-Z0-9]*)[^a-zA-Z0-9]",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "\\{(?P<var>[_a-zA-Z][_a-zA-Z0-9]*):(?P<re>.+)\\}",
    dialect = Python
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "\\{(?P<var>[_a-zA-Z][_a-zA-Z0-9]*):(?P<re>.+)\\}",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "data-media-id=\"([^\"]+/playlist\\.sxml)\"",
    dialect = Python
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "data-media-id=\"([^\"]+/playlist\\.sxml)\"",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "send an email to (?P<email>\\S+@\\S+) with subject",
    dialect = Python
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "send an email to (?P<email>\\S+@\\S+) with subject",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "<([^>]*\\srel\\s{0,10}=\\s{0,10}['\"]?([^'\" >]+)[^>]*)>",
    dialect = Python
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "<([^>]*\\srel\\s{0,10}=\\s{0,10}['\"]?([^'\" >]+)[^>]*)>",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "rand_aug_n=([-+]?\\d*)", dialect = Python);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "rand_aug_n=([-+]?\\d*)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "rand_aug_m=([-+]?\\d*)", dialect = Python);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "rand_aug_m=([-+]?\\d*)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "&(#?(x?))([^&;\\s]+);", dialect = Python);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "&(#?(x?))([^&;\\s]+);", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "<!-- DEPTH=(-?\\d+) -->", dialect = Python);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "<!-- DEPTH=(-?\\d+) -->", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "_([🔴🟠🟡🟢🔵][^_]*)_", dialect = Python);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "_([🔴🟠🟡🟢🔵][^_]*)_", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "-py(\\d\\.?\\d?)", dialect = Python);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "-py(\\d\\.?\\d?)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "pytest (\\d\\.\\d+\\.\\d+\\w*) \\(\\d{4}-\\d{2}-\\d{2}\\)",
    dialect = Python
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "pytest (\\d\\.\\d+\\.\\d+\\w*) \\(\\d{4}-\\d{2}-\\d{2}\\)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "<iframe width=\"100%\" src=\"(?P<url>//www\\.youtube-nocookie\\.com/embed/[^?\"]+)",
    dialect = Python
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "<iframe width=\"100%\" src=\"(?P<url>//www\\.youtube-nocookie\\.com/embed/[^?\"]+)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "<a href=\"(?P<url>http://www\\.youtube\\.com/watch\\?v=[^\"]+)\"><span><strong>External Link:</strong>",
    dialect = Python
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "<a href=\"(?P<url>http://www\\.youtube\\.com/watch\\?v=[^\"]+)\"><span><strong>External Link:</strong>",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "javascript:popup\\('(/player/[^']+)', 'listen'",
    dialect = Python
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "javascript:popup\\('(/player/[^']+)', 'listen'",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "install (?P<url>https?://\\S+)", dialect = Python);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "install (?P<url>https?://\\S+)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "  File \"(\\/.[^\"]*)\", line (\\d*),(.*)",
    dialect = Python
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "  File \"(\\/.[^\"]*)\", line (\\d*),(.*)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "ts([smun]):(.*)", dialect = Python);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "ts([smun]):(.*)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "conflict: (.+?) depends on (.+?) \\((.+?)\\)",
    dialect = Python
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "conflict: (.+?) depends on (.+?) \\((.+?)\\)",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "fact: (.+?) depends on (.+?) \\((.+?)\\)",
    dialect = Python
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "fact: (.+?) depends on (.+?) \\((.+?)\\)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "selecting (.+?) \\((.+?)\\)", dialect = Python);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "selecting (.+?) \\((.+?)\\)", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "s3://(.+?)/(.+)", dialect = Python);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "s3://(.+?)/(.+)", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "``(.+?)``", dialect = Python);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "``(.+?)``", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "%\\(([^)]+?)\\)s", dialect = Python);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "%\\(([^)]+?)\\)s", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "Co-authored-by: (.+?)<", dialect = Python);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "Co-authored-by: (.+?)<", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "__BINDMARKER_~~(.+?)~~", dialect = Python);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "__BINDMARKER_~~(.+?)~~", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "__(\\w+?)__\\s*=\\s*(.*)", dialect = Python);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "__(\\w+?)__\\s*=\\s*(.*)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 1106usize,
        id: "e30ac30cfa5f83e8",
        pattern: "(?:model\\.)?layers\\.(?P<bid>\\d+)\\.mlp\\.experts\\.gate_up_proj",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/modeling_gguf_pytorch_utils.py#L405",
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
        index: 8043usize,
        id: "8e9e83daae973064",
        pattern: "\\d[_\\d]*",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/YoutubeDL.py#L2656",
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
        index: 6116usize,
        id: "d09a2b94311f1f7c",
        pattern: "[^c*]\\s*[^\\s\\d\\t]",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L294",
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
        index: 3550usize,
        id: "1b64869089d2e5e8",
        pattern: ".. \\w+?::",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/cli/doc.py#L480",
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
        index: 5984usize,
        id: "2f0d3f4d25a64e18",
        pattern: "[^\\d]:\\d+",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/dialects/sqlite/pysqlite.py#L955",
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
        index: 439usize,
        id: "71d91b27e6808093",
        pattern: "&([a-zA-Z][-.a-zA-Z0-9]*)[^a-zA-Z0-9]",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/html/parser.py#L25",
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
        index: 8457usize,
        id: "3992d50c10e68090",
        pattern: "\\{(?P<var>[_a-zA-Z][_a-zA-Z0-9]*):(?P<re>.+)\\}",
        engine: "Python re",
        url: "https://github.com/aio-libs/aiohttp/blob/eb38b3cad06db0111bcfc637fae5bc6dfaa88ae9/aiohttp/web_urldispatcher.py#L404",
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
        index: 13179usize,
        id: "07c083bf84e8e7c8",
        pattern: "data-media-id=\"([^\"]+/playlist\\.sxml)\"",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/bbc.py#L971",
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
        index: 15189usize,
        id: "97ff29535145cfdf",
        pattern: "send an email to (?P<email>\\S+@\\S+) with subject",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L156",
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
        index: 15539usize,
        id: "91c576fdd94aff7c",
        pattern: "<([^>]*\\srel\\s{0,10}=\\s{0,10}['\"]?([^'\" >]+)[^>]*)>",
        engine: "Python re",
        url: "https://github.com/qaisamro/Project2TempMon/blob/b73948b7c6353477bc530dcb938709fa0716e125/.local/share/virtualenv/wheel/3.10/image/1/CopyPipInstall/setuptools-59.6.0-py3-none-any/setuptools/package_index.py#L200",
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
        index: 14979usize,
        id: "85fd41842454922e",
        pattern: "rand_aug_n=([-+]?\\d*)",
        engine: "Python re",
        url: "https://github.com/sgvaze/osr_closed_set_all_you_need/blob/3258f058d4fd75cb88e23d0bd638d24b629e60d3/utils/logfile_parser.py#L15",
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
        index: 14978usize,
        id: "e82ff013973cbd99",
        pattern: "rand_aug_m=([-+]?\\d*)",
        engine: "Python re",
        url: "https://github.com/sgvaze/osr_closed_set_all_you_need/blob/3258f058d4fd75cb88e23d0bd638d24b629e60d3/utils/logfile_parser.py#L14",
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
        index: 424usize,
        id: "4830379234958ef7",
        pattern: "&(#?(x?))([^&;\\s]+);",
        engine: "Python regex",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/models/bertweet/tokenization_bertweet.py#L527",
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
        index: 4198usize,
        id: "d082598826cad524",
        pattern: "<!-- DEPTH=(-?\\d+) -->",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/ext/imgmath.py#L66",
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
        index: 15483usize,
        id: "9e9b64b7c1bb8613",
        pattern: "_([🔴🟠🟡🟢🔵][^_]*)_",
        engine: "Python re",
        url: "https://github.com/nanase/claude-skills/blob/0d752060e7f7b2a3a792494088bdb4ad04a69a06/plugins/flow/skills/pr-review-loop/scripts/pr_findings.py#L19",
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
        index: 3403usize,
        id: "ec3ed05d4c714648",
        pattern: "-py(\\d\\.?\\d?)",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/distlib/util.py#L853",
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
        index: 13671usize,
        id: "a9ba3ccca0fa2601",
        pattern: "pytest (\\d\\.\\d+\\.\\d+\\w*) \\(\\d{4}-\\d{2}-\\d{2}\\)",
        engine: "Python re",
        url: "https://github.com/pytest-dev/pytest/blob/6a30f9e5764d106ce5a37e5bb706e797d46e318f/scripts/generate-gh-release-notes.py#L26",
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
        index: 4397usize,
        id: "89fcdea0c91691be",
        pattern: "<iframe width=\"100%\" src=\"(?P<url>//www\\.youtube-nocookie\\.com/embed/[^?\"]+)",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/abc.py#L125",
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
        index: 4349usize,
        id: "74b0259e5cee7643",
        pattern: "<a href=\"(?P<url>http://www\\.youtube\\.com/watch\\?v=[^\"]+)\"><span><strong>External Link:</strong>",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/abc.py#L122",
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
        index: 13495usize,
        id: "ef5ba05a7693f421",
        pattern: "javascript:popup\\('(/player/[^']+)', 'listen'",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/camfm.py#L36",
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
        index: 15231usize,
        id: "5de316c8913e6253",
        pattern: "install (?P<url>https?://\\S+)",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L370",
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
        index: 87usize,
        id: "7a74ff00359b3e41",
        pattern: "  File \"(\\/.[^\"]*)\", line (\\d*),(.*)",
        engine: "Python re",
        url: "https://github.com/locustio/locust/blob/d2a37f6b61600e5646eac61e4263081948c1b6c2/locust/contrib/fasthttp.py#L416",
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
        index: 13826usize,
        id: "3c74e9af454cb0b9",
        pattern: "ts([smun]):(.*)",
        engine: "Python re",
        url: "https://github.com/pandas-dev/pandas/blob/6eba694f5d8555717aea3acca35869537ba4856b/pandas/core/interchange/from_dataframe.py#L402",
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
        index: 13163usize,
        id: "1ebd3a004fe8b183",
        pattern: "conflict: (.+?) depends on (.+?) \\((.+?)\\)",
        engine: "Python re",
        url: "https://github.com/python-poetry/poetry/blob/5370f1397073fb885f2ad80816d03fc07c81c978/src/poetry/puzzle/provider.py#L920",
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
        index: 13266usize,
        id: "45aad34dfb991a53",
        pattern: "fact: (.+?) depends on (.+?) \\((.+?)\\)",
        engine: "Python re",
        url: "https://github.com/python-poetry/poetry/blob/5370f1397073fb885f2ad80816d03fc07c81c978/src/poetry/puzzle/provider.py#L876",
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
        index: 13725usize,
        id: "144151580de7ff1c",
        pattern: "selecting (.+?) \\((.+?)\\)",
        engine: "Python re",
        url: "https://github.com/python-poetry/poetry/blob/5370f1397073fb885f2ad80816d03fc07c81c978/src/poetry/puzzle/provider.py#L903",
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
        index: 13717usize,
        id: "3821a40d8bc6edab",
        pattern: "s3://(.+?)/(.+)",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/customizations/codedeploy/utils.py#L127",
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
        index: 15336usize,
        id: "1561fc4d200f1124",
        pattern: "``(.+?)``",
        engine: "Python re",
        url: "https://github.com/Snowflake-Labs/coco-skills/blob/de7ae178ee229a82719a829176a59288b5127cfa/skills/spark-migration/snowpark-connect/scripts/assessment/recipe_resolved_panel.py#L65",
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
        index: 404usize,
        id: "4478657805e5fc34",
        pattern: "%\\(([^)]+?)\\)s",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/sql/compiler.py#L1421",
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
        index: 4774usize,
        id: "56ae7907605eeca1",
        pattern: "Co-authored-by: (.+?)<",
        engine: "Python re",
        url: "https://github.com/pytest-dev/pytest/blob/6a30f9e5764d106ce5a37e5bb706e797d46e318f/scripts/release.py#L35",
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
        index: 12999usize,
        id: "f9abce59a71a02d6",
        pattern: "__BINDMARKER_~~(.+?)~~",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/sql/crud.py#L482",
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
        index: 12994usize,
        id: "d0e0b795f077cb9b",
        pattern: "__(\\w+?)__\\s*=\\s*(.*)",
        engine: "Python re",
        url: "https://github.com/celery/celery/blob/8d2bccca0478cad48f31a75eaebc0ce389f65425/setup.py#L51",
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
    fn setup_native_e30ac30cfa5f83e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E30AC30CFA5F83E8,
        GROUP_NAME,
        "count_python_model_layers_p_bid_e30ac30cfa5f83e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e30ac30cfa5f83e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e30ac30cfa5f83e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e30ac30cfa5f83e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e30ac30cfa5f83e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e30ac30cfa5f83e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e30ac30cfa5f83e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e30ac30cfa5f83e8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e30ac30cfa5f83e8)]
    #[bench::space_run(args = (8usize), setup = setup_native_e30ac30cfa5f83e8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e30ac30cfa5f83e8)]
    #[bench::alternating(args = (10usize), setup = setup_native_e30ac30cfa5f83e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e30ac30cfa5f83e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e30ac30cfa5f83e8)]
    fn native_e30ac30cfa5f83e8(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e30ac30cfa5f83e8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e30ac30cfa5f83e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E30AC30CFA5F83E8,
        GROUP_NAME,
        "count_rust_model_layers_p_bid_e30ac30cfa5f83e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e30ac30cfa5f83e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e30ac30cfa5f83e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e30ac30cfa5f83e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e30ac30cfa5f83e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e30ac30cfa5f83e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e30ac30cfa5f83e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e30ac30cfa5f83e8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e30ac30cfa5f83e8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e30ac30cfa5f83e8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e30ac30cfa5f83e8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e30ac30cfa5f83e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e30ac30cfa5f83e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e30ac30cfa5f83e8)]
    fn rust_e30ac30cfa5f83e8(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e30ac30cfa5f83e8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e30ac30cfa5f83e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E30AC30CFA5F83E8,
        GROUP_NAME,
        "count_rust_model_layers_p_bid_e30ac30cfa5f83e8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e30ac30cfa5f83e8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e30ac30cfa5f83e8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e30ac30cfa5f83e8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e30ac30cfa5f83e8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e30ac30cfa5f83e8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e30ac30cfa5f83e8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e30ac30cfa5f83e8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e30ac30cfa5f83e8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e30ac30cfa5f83e8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e30ac30cfa5f83e8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e30ac30cfa5f83e8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e30ac30cfa5f83e8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e30ac30cfa5f83e8)]
    fn reference_e30ac30cfa5f83e8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e30ac30cfa5f83e8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8e9e83daae973064(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8E9E83DAAE973064, GROUP_NAME, "count_rust_d_d_8e9e83daae973064")]
    #[bench::empty(args = (0usize), setup = setup_rust_8e9e83daae973064)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8e9e83daae973064)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8e9e83daae973064)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8e9e83daae973064)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8e9e83daae973064)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8e9e83daae973064)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8e9e83daae973064)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8e9e83daae973064)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8e9e83daae973064)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8e9e83daae973064)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8e9e83daae973064)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8e9e83daae973064)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8e9e83daae973064)]
    fn rust_8e9e83daae973064(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8e9e83daae973064"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8e9e83daae973064(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8E9E83DAAE973064,
        GROUP_NAME,
        "count_rust_d_d_8e9e83daae973064"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8e9e83daae973064)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8e9e83daae973064)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8e9e83daae973064)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8e9e83daae973064)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8e9e83daae973064)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8e9e83daae973064)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8e9e83daae973064)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8e9e83daae973064)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8e9e83daae973064)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8e9e83daae973064)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8e9e83daae973064)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8e9e83daae973064)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8e9e83daae973064)]
    fn reference_8e9e83daae973064(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8e9e83daae973064"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d09a2b94311f1f7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D09A2B94311F1F7C,
        GROUP_NAME,
        "count_python_c_s_s_d_d09a2b94311f1f7c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d09a2b94311f1f7c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d09a2b94311f1f7c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d09a2b94311f1f7c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d09a2b94311f1f7c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d09a2b94311f1f7c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d09a2b94311f1f7c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d09a2b94311f1f7c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d09a2b94311f1f7c)]
    #[bench::space_run(args = (8usize), setup = setup_native_d09a2b94311f1f7c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d09a2b94311f1f7c)]
    #[bench::alternating(args = (10usize), setup = setup_native_d09a2b94311f1f7c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d09a2b94311f1f7c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d09a2b94311f1f7c)]
    fn native_d09a2b94311f1f7c(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d09a2b94311f1f7c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d09a2b94311f1f7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D09A2B94311F1F7C,
        GROUP_NAME,
        "count_rust_c_s_s_d_d09a2b94311f1f7c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d09a2b94311f1f7c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d09a2b94311f1f7c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d09a2b94311f1f7c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d09a2b94311f1f7c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d09a2b94311f1f7c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d09a2b94311f1f7c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d09a2b94311f1f7c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d09a2b94311f1f7c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d09a2b94311f1f7c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d09a2b94311f1f7c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d09a2b94311f1f7c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d09a2b94311f1f7c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d09a2b94311f1f7c)]
    fn rust_d09a2b94311f1f7c(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d09a2b94311f1f7c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d09a2b94311f1f7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D09A2B94311F1F7C,
        GROUP_NAME,
        "count_rust_c_s_s_d_d09a2b94311f1f7c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d09a2b94311f1f7c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d09a2b94311f1f7c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d09a2b94311f1f7c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d09a2b94311f1f7c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d09a2b94311f1f7c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d09a2b94311f1f7c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d09a2b94311f1f7c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d09a2b94311f1f7c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d09a2b94311f1f7c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d09a2b94311f1f7c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d09a2b94311f1f7c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d09a2b94311f1f7c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d09a2b94311f1f7c)]
    fn reference_d09a2b94311f1f7c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d09a2b94311f1f7c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1b64869089d2e5e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_1B64869089D2E5E8, GROUP_NAME, "count_python_w_1b64869089d2e5e8")]
    #[bench::empty(args = (0usize), setup = setup_native_1b64869089d2e5e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1b64869089d2e5e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1b64869089d2e5e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1b64869089d2e5e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1b64869089d2e5e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1b64869089d2e5e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1b64869089d2e5e8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1b64869089d2e5e8)]
    #[bench::space_run(args = (8usize), setup = setup_native_1b64869089d2e5e8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1b64869089d2e5e8)]
    #[bench::alternating(args = (10usize), setup = setup_native_1b64869089d2e5e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1b64869089d2e5e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1b64869089d2e5e8)]
    fn native_1b64869089d2e5e8(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1b64869089d2e5e8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b64869089d2e5e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1B64869089D2E5E8, GROUP_NAME, "count_rust_w_1b64869089d2e5e8")]
    #[bench::empty(args = (0usize), setup = setup_rust_1b64869089d2e5e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b64869089d2e5e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b64869089d2e5e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b64869089d2e5e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b64869089d2e5e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b64869089d2e5e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b64869089d2e5e8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b64869089d2e5e8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b64869089d2e5e8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b64869089d2e5e8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b64869089d2e5e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b64869089d2e5e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b64869089d2e5e8)]
    fn rust_1b64869089d2e5e8(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b64869089d2e5e8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b64869089d2e5e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B64869089D2E5E8,
        GROUP_NAME,
        "count_rust_w_1b64869089d2e5e8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b64869089d2e5e8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b64869089d2e5e8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b64869089d2e5e8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b64869089d2e5e8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b64869089d2e5e8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b64869089d2e5e8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b64869089d2e5e8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b64869089d2e5e8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b64869089d2e5e8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b64869089d2e5e8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b64869089d2e5e8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b64869089d2e5e8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b64869089d2e5e8)]
    fn reference_1b64869089d2e5e8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b64869089d2e5e8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2f0d3f4d25a64e18(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2F0D3F4D25A64E18, GROUP_NAME, "count_rust_d_d_2f0d3f4d25a64e18")]
    #[bench::empty(args = (0usize), setup = setup_rust_2f0d3f4d25a64e18)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2f0d3f4d25a64e18)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2f0d3f4d25a64e18)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2f0d3f4d25a64e18)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2f0d3f4d25a64e18)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2f0d3f4d25a64e18)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2f0d3f4d25a64e18)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2f0d3f4d25a64e18)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2f0d3f4d25a64e18)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2f0d3f4d25a64e18)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2f0d3f4d25a64e18)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2f0d3f4d25a64e18)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2f0d3f4d25a64e18)]
    fn rust_2f0d3f4d25a64e18(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2f0d3f4d25a64e18"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f0d3f4d25a64e18(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F0D3F4D25A64E18,
        GROUP_NAME,
        "count_rust_d_d_2f0d3f4d25a64e18"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f0d3f4d25a64e18)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f0d3f4d25a64e18)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f0d3f4d25a64e18)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f0d3f4d25a64e18)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f0d3f4d25a64e18)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f0d3f4d25a64e18)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f0d3f4d25a64e18)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f0d3f4d25a64e18)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f0d3f4d25a64e18)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f0d3f4d25a64e18)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f0d3f4d25a64e18)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f0d3f4d25a64e18)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f0d3f4d25a64e18)]
    fn reference_2f0d3f4d25a64e18(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f0d3f4d25a64e18"
        );
        std::hint::black_box(result)
    }
    fn setup_native_71d91b27e6808093(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_71D91B27E6808093,
        GROUP_NAME,
        "count_python_a_za_z_a_71d91b27e6808093"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_71d91b27e6808093)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_71d91b27e6808093)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_71d91b27e6808093)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_71d91b27e6808093)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_71d91b27e6808093)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_71d91b27e6808093)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_71d91b27e6808093)]
    #[bench::zero_run(args = (7usize), setup = setup_native_71d91b27e6808093)]
    #[bench::space_run(args = (8usize), setup = setup_native_71d91b27e6808093)]
    #[bench::newline_run(args = (9usize), setup = setup_native_71d91b27e6808093)]
    #[bench::alternating(args = (10usize), setup = setup_native_71d91b27e6808093)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_71d91b27e6808093)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_71d91b27e6808093)]
    fn native_71d91b27e6808093(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_71d91b27e6808093"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_71d91b27e6808093(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_71D91B27E6808093,
        GROUP_NAME,
        "count_rust_a_za_z_a_71d91b27e6808093"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_71d91b27e6808093)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_71d91b27e6808093)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_71d91b27e6808093)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_71d91b27e6808093)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_71d91b27e6808093)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_71d91b27e6808093)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_71d91b27e6808093)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_71d91b27e6808093)]
    #[bench::space_run(args = (8usize), setup = setup_rust_71d91b27e6808093)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_71d91b27e6808093)]
    #[bench::alternating(args = (10usize), setup = setup_rust_71d91b27e6808093)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_71d91b27e6808093)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_71d91b27e6808093)]
    fn rust_71d91b27e6808093(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_71d91b27e6808093"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_71d91b27e6808093(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_71D91B27E6808093,
        GROUP_NAME,
        "count_rust_a_za_z_a_71d91b27e6808093"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_71d91b27e6808093)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_71d91b27e6808093)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_71d91b27e6808093)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_71d91b27e6808093)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_71d91b27e6808093)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_71d91b27e6808093)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_71d91b27e6808093)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_71d91b27e6808093)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_71d91b27e6808093)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_71d91b27e6808093)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_71d91b27e6808093)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_71d91b27e6808093)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_71d91b27e6808093)]
    fn reference_71d91b27e6808093(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_71d91b27e6808093"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3992d50c10e68090(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3992D50C10E68090,
        GROUP_NAME,
        "count_python_p_var_a_za_3992d50c10e68090"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3992d50c10e68090)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3992d50c10e68090)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3992d50c10e68090)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3992d50c10e68090)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3992d50c10e68090)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3992d50c10e68090)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3992d50c10e68090)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3992d50c10e68090)]
    #[bench::space_run(args = (8usize), setup = setup_native_3992d50c10e68090)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3992d50c10e68090)]
    #[bench::alternating(args = (10usize), setup = setup_native_3992d50c10e68090)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3992d50c10e68090)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3992d50c10e68090)]
    fn native_3992d50c10e68090(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3992d50c10e68090"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3992d50c10e68090(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3992D50C10E68090,
        GROUP_NAME,
        "count_rust_p_var_a_za_3992d50c10e68090"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3992d50c10e68090)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3992d50c10e68090)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3992d50c10e68090)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3992d50c10e68090)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3992d50c10e68090)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3992d50c10e68090)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3992d50c10e68090)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3992d50c10e68090)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3992d50c10e68090)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3992d50c10e68090)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3992d50c10e68090)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3992d50c10e68090)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3992d50c10e68090)]
    fn rust_3992d50c10e68090(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3992d50c10e68090"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3992d50c10e68090(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3992D50C10E68090,
        GROUP_NAME,
        "count_rust_p_var_a_za_3992d50c10e68090"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3992d50c10e68090)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3992d50c10e68090)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3992d50c10e68090)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3992d50c10e68090)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3992d50c10e68090)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3992d50c10e68090)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3992d50c10e68090)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3992d50c10e68090)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3992d50c10e68090)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3992d50c10e68090)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3992d50c10e68090)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3992d50c10e68090)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3992d50c10e68090)]
    fn reference_3992d50c10e68090(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3992d50c10e68090"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_07c083bf84e8e7c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_07C083BF84E8E7C8,
        GROUP_NAME,
        "count_rust_data_media_id_playlist_07c083bf84e8e7c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_07c083bf84e8e7c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_07c083bf84e8e7c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_07c083bf84e8e7c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_07c083bf84e8e7c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_07c083bf84e8e7c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_07c083bf84e8e7c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_07c083bf84e8e7c8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_07c083bf84e8e7c8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_07c083bf84e8e7c8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_07c083bf84e8e7c8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_07c083bf84e8e7c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_07c083bf84e8e7c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_07c083bf84e8e7c8)]
    fn rust_07c083bf84e8e7c8(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_07c083bf84e8e7c8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_07c083bf84e8e7c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_07C083BF84E8E7C8,
        GROUP_NAME,
        "count_rust_data_media_id_playlist_07c083bf84e8e7c8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_07c083bf84e8e7c8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_07c083bf84e8e7c8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_07c083bf84e8e7c8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_07c083bf84e8e7c8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_07c083bf84e8e7c8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_07c083bf84e8e7c8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_07c083bf84e8e7c8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_07c083bf84e8e7c8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_07c083bf84e8e7c8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_07c083bf84e8e7c8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_07c083bf84e8e7c8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_07c083bf84e8e7c8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_07c083bf84e8e7c8)]
    fn reference_07c083bf84e8e7c8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_07c083bf84e8e7c8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_97ff29535145cfdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_97FF29535145CFDF,
        GROUP_NAME,
        "count_python_send_an_email_to_97ff29535145cfdf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_97ff29535145cfdf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_97ff29535145cfdf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_97ff29535145cfdf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_97ff29535145cfdf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_97ff29535145cfdf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_97ff29535145cfdf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_97ff29535145cfdf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_97ff29535145cfdf)]
    #[bench::space_run(args = (8usize), setup = setup_native_97ff29535145cfdf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_97ff29535145cfdf)]
    #[bench::alternating(args = (10usize), setup = setup_native_97ff29535145cfdf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_97ff29535145cfdf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_97ff29535145cfdf)]
    fn native_97ff29535145cfdf(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_97ff29535145cfdf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_97ff29535145cfdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_97FF29535145CFDF,
        GROUP_NAME,
        "count_rust_send_an_email_to_97ff29535145cfdf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_97ff29535145cfdf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_97ff29535145cfdf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_97ff29535145cfdf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_97ff29535145cfdf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_97ff29535145cfdf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_97ff29535145cfdf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_97ff29535145cfdf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_97ff29535145cfdf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_97ff29535145cfdf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_97ff29535145cfdf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_97ff29535145cfdf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_97ff29535145cfdf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_97ff29535145cfdf)]
    fn rust_97ff29535145cfdf(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_97ff29535145cfdf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_97ff29535145cfdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_97FF29535145CFDF,
        GROUP_NAME,
        "count_rust_send_an_email_to_97ff29535145cfdf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_97ff29535145cfdf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_97ff29535145cfdf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_97ff29535145cfdf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_97ff29535145cfdf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_97ff29535145cfdf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_97ff29535145cfdf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_97ff29535145cfdf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_97ff29535145cfdf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_97ff29535145cfdf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_97ff29535145cfdf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_97ff29535145cfdf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_97ff29535145cfdf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_97ff29535145cfdf)]
    fn reference_97ff29535145cfdf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_97ff29535145cfdf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_91c576fdd94aff7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_91C576FDD94AFF7C,
        GROUP_NAME,
        "count_python_srel_s_0_10_91c576fdd94aff7c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_91c576fdd94aff7c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_91c576fdd94aff7c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_91c576fdd94aff7c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_91c576fdd94aff7c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_91c576fdd94aff7c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_91c576fdd94aff7c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_91c576fdd94aff7c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_91c576fdd94aff7c)]
    #[bench::space_run(args = (8usize), setup = setup_native_91c576fdd94aff7c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_91c576fdd94aff7c)]
    #[bench::alternating(args = (10usize), setup = setup_native_91c576fdd94aff7c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_91c576fdd94aff7c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_91c576fdd94aff7c)]
    fn native_91c576fdd94aff7c(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_91c576fdd94aff7c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_91c576fdd94aff7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_91C576FDD94AFF7C,
        GROUP_NAME,
        "count_rust_srel_s_0_10_91c576fdd94aff7c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_91c576fdd94aff7c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_91c576fdd94aff7c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_91c576fdd94aff7c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_91c576fdd94aff7c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_91c576fdd94aff7c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_91c576fdd94aff7c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_91c576fdd94aff7c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_91c576fdd94aff7c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_91c576fdd94aff7c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_91c576fdd94aff7c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_91c576fdd94aff7c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_91c576fdd94aff7c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_91c576fdd94aff7c)]
    fn rust_91c576fdd94aff7c(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_91c576fdd94aff7c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_91c576fdd94aff7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_91C576FDD94AFF7C,
        GROUP_NAME,
        "count_rust_srel_s_0_10_91c576fdd94aff7c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_91c576fdd94aff7c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_91c576fdd94aff7c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_91c576fdd94aff7c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_91c576fdd94aff7c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_91c576fdd94aff7c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_91c576fdd94aff7c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_91c576fdd94aff7c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_91c576fdd94aff7c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_91c576fdd94aff7c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_91c576fdd94aff7c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_91c576fdd94aff7c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_91c576fdd94aff7c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_91c576fdd94aff7c)]
    fn reference_91c576fdd94aff7c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_91c576fdd94aff7c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_85fd41842454922e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_85FD41842454922E,
        GROUP_NAME,
        "count_python_rand_aug_n_d_85fd41842454922e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_85fd41842454922e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_85fd41842454922e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_85fd41842454922e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_85fd41842454922e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_85fd41842454922e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_85fd41842454922e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_85fd41842454922e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_85fd41842454922e)]
    #[bench::space_run(args = (8usize), setup = setup_native_85fd41842454922e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_85fd41842454922e)]
    #[bench::alternating(args = (10usize), setup = setup_native_85fd41842454922e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_85fd41842454922e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_85fd41842454922e)]
    fn native_85fd41842454922e(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_85fd41842454922e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_85fd41842454922e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_85FD41842454922E,
        GROUP_NAME,
        "count_rust_rand_aug_n_d_85fd41842454922e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_85fd41842454922e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_85fd41842454922e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_85fd41842454922e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_85fd41842454922e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_85fd41842454922e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_85fd41842454922e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_85fd41842454922e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_85fd41842454922e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_85fd41842454922e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_85fd41842454922e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_85fd41842454922e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_85fd41842454922e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_85fd41842454922e)]
    fn rust_85fd41842454922e(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_85fd41842454922e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_85fd41842454922e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_85FD41842454922E,
        GROUP_NAME,
        "count_rust_rand_aug_n_d_85fd41842454922e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_85fd41842454922e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_85fd41842454922e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_85fd41842454922e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_85fd41842454922e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_85fd41842454922e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_85fd41842454922e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_85fd41842454922e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_85fd41842454922e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_85fd41842454922e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_85fd41842454922e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_85fd41842454922e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_85fd41842454922e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_85fd41842454922e)]
    fn reference_85fd41842454922e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_85fd41842454922e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e82ff013973cbd99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E82FF013973CBD99,
        GROUP_NAME,
        "count_python_rand_aug_m_d_e82ff013973cbd99"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e82ff013973cbd99)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e82ff013973cbd99)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e82ff013973cbd99)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e82ff013973cbd99)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e82ff013973cbd99)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e82ff013973cbd99)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e82ff013973cbd99)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e82ff013973cbd99)]
    #[bench::space_run(args = (8usize), setup = setup_native_e82ff013973cbd99)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e82ff013973cbd99)]
    #[bench::alternating(args = (10usize), setup = setup_native_e82ff013973cbd99)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e82ff013973cbd99)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e82ff013973cbd99)]
    fn native_e82ff013973cbd99(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e82ff013973cbd99"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e82ff013973cbd99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E82FF013973CBD99,
        GROUP_NAME,
        "count_rust_rand_aug_m_d_e82ff013973cbd99"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e82ff013973cbd99)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e82ff013973cbd99)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e82ff013973cbd99)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e82ff013973cbd99)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e82ff013973cbd99)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e82ff013973cbd99)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e82ff013973cbd99)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e82ff013973cbd99)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e82ff013973cbd99)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e82ff013973cbd99)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e82ff013973cbd99)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e82ff013973cbd99)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e82ff013973cbd99)]
    fn rust_e82ff013973cbd99(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e82ff013973cbd99"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e82ff013973cbd99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E82FF013973CBD99,
        GROUP_NAME,
        "count_rust_rand_aug_m_d_e82ff013973cbd99"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e82ff013973cbd99)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e82ff013973cbd99)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e82ff013973cbd99)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e82ff013973cbd99)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e82ff013973cbd99)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e82ff013973cbd99)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e82ff013973cbd99)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e82ff013973cbd99)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e82ff013973cbd99)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e82ff013973cbd99)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e82ff013973cbd99)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e82ff013973cbd99)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e82ff013973cbd99)]
    fn reference_e82ff013973cbd99(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e82ff013973cbd99"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4830379234958ef7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4830379234958EF7,
        GROUP_NAME,
        "count_python_x_s_4830379234958ef7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4830379234958ef7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4830379234958ef7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4830379234958ef7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4830379234958ef7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4830379234958ef7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4830379234958ef7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4830379234958ef7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4830379234958ef7)]
    #[bench::space_run(args = (8usize), setup = setup_native_4830379234958ef7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4830379234958ef7)]
    #[bench::alternating(args = (10usize), setup = setup_native_4830379234958ef7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4830379234958ef7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4830379234958ef7)]
    fn native_4830379234958ef7(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4830379234958ef7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4830379234958ef7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4830379234958EF7, GROUP_NAME, "count_rust_x_s_4830379234958ef7")]
    #[bench::empty(args = (0usize), setup = setup_rust_4830379234958ef7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4830379234958ef7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4830379234958ef7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4830379234958ef7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4830379234958ef7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4830379234958ef7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4830379234958ef7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4830379234958ef7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4830379234958ef7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4830379234958ef7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4830379234958ef7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4830379234958ef7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4830379234958ef7)]
    fn rust_4830379234958ef7(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4830379234958ef7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4830379234958ef7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4830379234958EF7,
        GROUP_NAME,
        "count_rust_x_s_4830379234958ef7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4830379234958ef7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4830379234958ef7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4830379234958ef7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4830379234958ef7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4830379234958ef7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4830379234958ef7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4830379234958ef7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4830379234958ef7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4830379234958ef7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4830379234958ef7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4830379234958ef7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4830379234958ef7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4830379234958ef7)]
    fn reference_4830379234958ef7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4830379234958ef7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d082598826cad524(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D082598826CAD524,
        GROUP_NAME,
        "count_python_depth_d_d082598826cad524"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d082598826cad524)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d082598826cad524)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d082598826cad524)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d082598826cad524)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d082598826cad524)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d082598826cad524)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d082598826cad524)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d082598826cad524)]
    #[bench::space_run(args = (8usize), setup = setup_native_d082598826cad524)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d082598826cad524)]
    #[bench::alternating(args = (10usize), setup = setup_native_d082598826cad524)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d082598826cad524)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d082598826cad524)]
    fn native_d082598826cad524(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d082598826cad524"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d082598826cad524(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D082598826CAD524,
        GROUP_NAME,
        "count_rust_depth_d_d082598826cad524"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d082598826cad524)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d082598826cad524)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d082598826cad524)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d082598826cad524)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d082598826cad524)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d082598826cad524)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d082598826cad524)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d082598826cad524)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d082598826cad524)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d082598826cad524)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d082598826cad524)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d082598826cad524)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d082598826cad524)]
    fn rust_d082598826cad524(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d082598826cad524"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d082598826cad524(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D082598826CAD524,
        GROUP_NAME,
        "count_rust_depth_d_d082598826cad524"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d082598826cad524)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d082598826cad524)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d082598826cad524)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d082598826cad524)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d082598826cad524)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d082598826cad524)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d082598826cad524)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d082598826cad524)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d082598826cad524)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d082598826cad524)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d082598826cad524)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d082598826cad524)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d082598826cad524)]
    fn reference_d082598826cad524(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d082598826cad524"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9e9b64b7c1bb8613(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9E9B64B7C1BB8613,
        GROUP_NAME,
        "count_python_pattern_9e9b64b7c1bb8613"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9e9b64b7c1bb8613)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9e9b64b7c1bb8613)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9e9b64b7c1bb8613)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9e9b64b7c1bb8613)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9e9b64b7c1bb8613)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9e9b64b7c1bb8613)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9e9b64b7c1bb8613)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9e9b64b7c1bb8613)]
    #[bench::space_run(args = (8usize), setup = setup_native_9e9b64b7c1bb8613)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9e9b64b7c1bb8613)]
    #[bench::alternating(args = (10usize), setup = setup_native_9e9b64b7c1bb8613)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9e9b64b7c1bb8613)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9e9b64b7c1bb8613)]
    fn native_9e9b64b7c1bb8613(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9e9b64b7c1bb8613"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9e9b64b7c1bb8613(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9E9B64B7C1BB8613,
        GROUP_NAME,
        "count_rust_pattern_9e9b64b7c1bb8613"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9e9b64b7c1bb8613)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9e9b64b7c1bb8613)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9e9b64b7c1bb8613)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9e9b64b7c1bb8613)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9e9b64b7c1bb8613)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9e9b64b7c1bb8613)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9e9b64b7c1bb8613)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9e9b64b7c1bb8613)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9e9b64b7c1bb8613)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9e9b64b7c1bb8613)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9e9b64b7c1bb8613)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9e9b64b7c1bb8613)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9e9b64b7c1bb8613)]
    fn rust_9e9b64b7c1bb8613(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9e9b64b7c1bb8613"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9e9b64b7c1bb8613(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9E9B64B7C1BB8613,
        GROUP_NAME,
        "count_rust_pattern_9e9b64b7c1bb8613"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9e9b64b7c1bb8613)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9e9b64b7c1bb8613)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9e9b64b7c1bb8613)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9e9b64b7c1bb8613)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9e9b64b7c1bb8613)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9e9b64b7c1bb8613)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9e9b64b7c1bb8613)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9e9b64b7c1bb8613)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9e9b64b7c1bb8613)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9e9b64b7c1bb8613)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9e9b64b7c1bb8613)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9e9b64b7c1bb8613)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9e9b64b7c1bb8613)]
    fn reference_9e9b64b7c1bb8613(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9e9b64b7c1bb8613"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ec3ed05d4c714648(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EC3ED05D4C714648,
        GROUP_NAME,
        "count_python_py_d_d_ec3ed05d4c714648"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ec3ed05d4c714648)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ec3ed05d4c714648)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ec3ed05d4c714648)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ec3ed05d4c714648)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ec3ed05d4c714648)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ec3ed05d4c714648)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ec3ed05d4c714648)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ec3ed05d4c714648)]
    #[bench::space_run(args = (8usize), setup = setup_native_ec3ed05d4c714648)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ec3ed05d4c714648)]
    #[bench::alternating(args = (10usize), setup = setup_native_ec3ed05d4c714648)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ec3ed05d4c714648)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ec3ed05d4c714648)]
    fn native_ec3ed05d4c714648(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ec3ed05d4c714648"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec3ed05d4c714648(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EC3ED05D4C714648,
        GROUP_NAME,
        "count_rust_py_d_d_ec3ed05d4c714648"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ec3ed05d4c714648)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec3ed05d4c714648)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec3ed05d4c714648)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec3ed05d4c714648)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec3ed05d4c714648)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec3ed05d4c714648)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec3ed05d4c714648)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec3ed05d4c714648)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec3ed05d4c714648)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec3ed05d4c714648)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec3ed05d4c714648)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec3ed05d4c714648)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec3ed05d4c714648)]
    fn rust_ec3ed05d4c714648(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec3ed05d4c714648"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec3ed05d4c714648(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC3ED05D4C714648,
        GROUP_NAME,
        "count_rust_py_d_d_ec3ed05d4c714648"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec3ed05d4c714648)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec3ed05d4c714648)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec3ed05d4c714648)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec3ed05d4c714648)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec3ed05d4c714648)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec3ed05d4c714648)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec3ed05d4c714648)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec3ed05d4c714648)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec3ed05d4c714648)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec3ed05d4c714648)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec3ed05d4c714648)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec3ed05d4c714648)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec3ed05d4c714648)]
    fn reference_ec3ed05d4c714648(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec3ed05d4c714648"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a9ba3ccca0fa2601(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A9BA3CCCA0FA2601,
        GROUP_NAME,
        "count_python_pytest_d_d_d_a9ba3ccca0fa2601"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a9ba3ccca0fa2601)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a9ba3ccca0fa2601)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a9ba3ccca0fa2601)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a9ba3ccca0fa2601)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a9ba3ccca0fa2601)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a9ba3ccca0fa2601)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a9ba3ccca0fa2601)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a9ba3ccca0fa2601)]
    #[bench::space_run(args = (8usize), setup = setup_native_a9ba3ccca0fa2601)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a9ba3ccca0fa2601)]
    #[bench::alternating(args = (10usize), setup = setup_native_a9ba3ccca0fa2601)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a9ba3ccca0fa2601)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a9ba3ccca0fa2601)]
    fn native_a9ba3ccca0fa2601(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a9ba3ccca0fa2601"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a9ba3ccca0fa2601(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A9BA3CCCA0FA2601,
        GROUP_NAME,
        "count_rust_pytest_d_d_d_a9ba3ccca0fa2601"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a9ba3ccca0fa2601)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a9ba3ccca0fa2601)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a9ba3ccca0fa2601)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a9ba3ccca0fa2601)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a9ba3ccca0fa2601)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a9ba3ccca0fa2601)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a9ba3ccca0fa2601)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a9ba3ccca0fa2601)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a9ba3ccca0fa2601)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a9ba3ccca0fa2601)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a9ba3ccca0fa2601)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a9ba3ccca0fa2601)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a9ba3ccca0fa2601)]
    fn rust_a9ba3ccca0fa2601(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a9ba3ccca0fa2601"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a9ba3ccca0fa2601(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A9BA3CCCA0FA2601,
        GROUP_NAME,
        "count_rust_pytest_d_d_d_a9ba3ccca0fa2601"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a9ba3ccca0fa2601)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a9ba3ccca0fa2601)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a9ba3ccca0fa2601)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a9ba3ccca0fa2601)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a9ba3ccca0fa2601)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a9ba3ccca0fa2601)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a9ba3ccca0fa2601)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a9ba3ccca0fa2601)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a9ba3ccca0fa2601)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a9ba3ccca0fa2601)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a9ba3ccca0fa2601)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a9ba3ccca0fa2601)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a9ba3ccca0fa2601)]
    fn reference_a9ba3ccca0fa2601(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a9ba3ccca0fa2601"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_89fcdea0c91691be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_89FCDEA0C91691BE,
        GROUP_NAME,
        "count_rust_iframe_width_100_src_89fcdea0c91691be"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_89fcdea0c91691be)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_89fcdea0c91691be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_89fcdea0c91691be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_89fcdea0c91691be)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_89fcdea0c91691be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_89fcdea0c91691be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_89fcdea0c91691be)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_89fcdea0c91691be)]
    #[bench::space_run(args = (8usize), setup = setup_rust_89fcdea0c91691be)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_89fcdea0c91691be)]
    #[bench::alternating(args = (10usize), setup = setup_rust_89fcdea0c91691be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_89fcdea0c91691be)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_89fcdea0c91691be)]
    fn rust_89fcdea0c91691be(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_89fcdea0c91691be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_89fcdea0c91691be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_89FCDEA0C91691BE,
        GROUP_NAME,
        "count_rust_iframe_width_100_src_89fcdea0c91691be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_89fcdea0c91691be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_89fcdea0c91691be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_89fcdea0c91691be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_89fcdea0c91691be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_89fcdea0c91691be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_89fcdea0c91691be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_89fcdea0c91691be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_89fcdea0c91691be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_89fcdea0c91691be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_89fcdea0c91691be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_89fcdea0c91691be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_89fcdea0c91691be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_89fcdea0c91691be)]
    fn reference_89fcdea0c91691be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_89fcdea0c91691be"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_74b0259e5cee7643(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_74B0259E5CEE7643,
        GROUP_NAME,
        "count_rust_a_href_p_url_74b0259e5cee7643"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_74b0259e5cee7643)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_74b0259e5cee7643)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_74b0259e5cee7643)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_74b0259e5cee7643)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_74b0259e5cee7643)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_74b0259e5cee7643)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_74b0259e5cee7643)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_74b0259e5cee7643)]
    #[bench::space_run(args = (8usize), setup = setup_rust_74b0259e5cee7643)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_74b0259e5cee7643)]
    #[bench::alternating(args = (10usize), setup = setup_rust_74b0259e5cee7643)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_74b0259e5cee7643)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_74b0259e5cee7643)]
    fn rust_74b0259e5cee7643(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_74b0259e5cee7643"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_74b0259e5cee7643(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_74B0259E5CEE7643,
        GROUP_NAME,
        "count_rust_a_href_p_url_74b0259e5cee7643"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_74b0259e5cee7643)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_74b0259e5cee7643)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_74b0259e5cee7643)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_74b0259e5cee7643)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_74b0259e5cee7643)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_74b0259e5cee7643)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_74b0259e5cee7643)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_74b0259e5cee7643)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_74b0259e5cee7643)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_74b0259e5cee7643)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_74b0259e5cee7643)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_74b0259e5cee7643)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_74b0259e5cee7643)]
    fn reference_74b0259e5cee7643(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_74b0259e5cee7643"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ef5ba05a7693f421(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EF5BA05A7693F421,
        GROUP_NAME,
        "count_rust_javascript_popup_player_list_ef5ba05a7693f421"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ef5ba05a7693f421)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ef5ba05a7693f421)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ef5ba05a7693f421)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ef5ba05a7693f421)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ef5ba05a7693f421)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ef5ba05a7693f421)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ef5ba05a7693f421)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ef5ba05a7693f421)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ef5ba05a7693f421)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ef5ba05a7693f421)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ef5ba05a7693f421)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ef5ba05a7693f421)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ef5ba05a7693f421)]
    fn rust_ef5ba05a7693f421(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ef5ba05a7693f421"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ef5ba05a7693f421(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EF5BA05A7693F421,
        GROUP_NAME,
        "count_rust_javascript_popup_player_list_ef5ba05a7693f421"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ef5ba05a7693f421)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ef5ba05a7693f421)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ef5ba05a7693f421)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ef5ba05a7693f421)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ef5ba05a7693f421)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ef5ba05a7693f421)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ef5ba05a7693f421)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ef5ba05a7693f421)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ef5ba05a7693f421)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ef5ba05a7693f421)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ef5ba05a7693f421)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ef5ba05a7693f421)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ef5ba05a7693f421)]
    fn reference_ef5ba05a7693f421(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ef5ba05a7693f421"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5de316c8913e6253(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5DE316C8913E6253,
        GROUP_NAME,
        "count_python_install_p_url_https_5de316c8913e6253"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5de316c8913e6253)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5de316c8913e6253)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5de316c8913e6253)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5de316c8913e6253)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5de316c8913e6253)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5de316c8913e6253)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5de316c8913e6253)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5de316c8913e6253)]
    #[bench::space_run(args = (8usize), setup = setup_native_5de316c8913e6253)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5de316c8913e6253)]
    #[bench::alternating(args = (10usize), setup = setup_native_5de316c8913e6253)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5de316c8913e6253)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5de316c8913e6253)]
    fn native_5de316c8913e6253(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5de316c8913e6253"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5de316c8913e6253(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5DE316C8913E6253,
        GROUP_NAME,
        "count_rust_install_p_url_https_5de316c8913e6253"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5de316c8913e6253)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5de316c8913e6253)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5de316c8913e6253)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5de316c8913e6253)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5de316c8913e6253)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5de316c8913e6253)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5de316c8913e6253)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5de316c8913e6253)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5de316c8913e6253)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5de316c8913e6253)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5de316c8913e6253)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5de316c8913e6253)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5de316c8913e6253)]
    fn rust_5de316c8913e6253(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5de316c8913e6253"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5de316c8913e6253(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5DE316C8913E6253,
        GROUP_NAME,
        "count_rust_install_p_url_https_5de316c8913e6253"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5de316c8913e6253)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5de316c8913e6253)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5de316c8913e6253)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5de316c8913e6253)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5de316c8913e6253)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5de316c8913e6253)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5de316c8913e6253)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5de316c8913e6253)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5de316c8913e6253)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5de316c8913e6253)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5de316c8913e6253)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5de316c8913e6253)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5de316c8913e6253)]
    fn reference_5de316c8913e6253(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5de316c8913e6253"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7a74ff00359b3e41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7A74FF00359B3E41,
        GROUP_NAME,
        "count_python_file_line_d_7a74ff00359b3e41"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7a74ff00359b3e41)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7a74ff00359b3e41)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7a74ff00359b3e41)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7a74ff00359b3e41)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7a74ff00359b3e41)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7a74ff00359b3e41)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7a74ff00359b3e41)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7a74ff00359b3e41)]
    #[bench::space_run(args = (8usize), setup = setup_native_7a74ff00359b3e41)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7a74ff00359b3e41)]
    #[bench::alternating(args = (10usize), setup = setup_native_7a74ff00359b3e41)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7a74ff00359b3e41)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7a74ff00359b3e41)]
    fn native_7a74ff00359b3e41(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7a74ff00359b3e41"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7a74ff00359b3e41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7A74FF00359B3E41,
        GROUP_NAME,
        "count_rust_file_line_d_7a74ff00359b3e41"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7a74ff00359b3e41)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7a74ff00359b3e41)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7a74ff00359b3e41)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7a74ff00359b3e41)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7a74ff00359b3e41)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7a74ff00359b3e41)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7a74ff00359b3e41)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7a74ff00359b3e41)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7a74ff00359b3e41)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7a74ff00359b3e41)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7a74ff00359b3e41)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7a74ff00359b3e41)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7a74ff00359b3e41)]
    fn rust_7a74ff00359b3e41(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7a74ff00359b3e41"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a74ff00359b3e41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A74FF00359B3E41,
        GROUP_NAME,
        "count_rust_file_line_d_7a74ff00359b3e41"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a74ff00359b3e41)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a74ff00359b3e41)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a74ff00359b3e41)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a74ff00359b3e41)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a74ff00359b3e41)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a74ff00359b3e41)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a74ff00359b3e41)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a74ff00359b3e41)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a74ff00359b3e41)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a74ff00359b3e41)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a74ff00359b3e41)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a74ff00359b3e41)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a74ff00359b3e41)]
    fn reference_7a74ff00359b3e41(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a74ff00359b3e41"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3c74e9af454cb0b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3C74E9AF454CB0B9,
        GROUP_NAME,
        "count_rust_ts_smun_3c74e9af454cb0b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3c74e9af454cb0b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3c74e9af454cb0b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3c74e9af454cb0b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3c74e9af454cb0b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3c74e9af454cb0b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3c74e9af454cb0b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3c74e9af454cb0b9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3c74e9af454cb0b9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3c74e9af454cb0b9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3c74e9af454cb0b9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3c74e9af454cb0b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3c74e9af454cb0b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3c74e9af454cb0b9)]
    fn rust_3c74e9af454cb0b9(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3c74e9af454cb0b9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3c74e9af454cb0b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3C74E9AF454CB0B9,
        GROUP_NAME,
        "count_rust_ts_smun_3c74e9af454cb0b9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3c74e9af454cb0b9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3c74e9af454cb0b9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3c74e9af454cb0b9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3c74e9af454cb0b9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3c74e9af454cb0b9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3c74e9af454cb0b9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3c74e9af454cb0b9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3c74e9af454cb0b9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3c74e9af454cb0b9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3c74e9af454cb0b9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3c74e9af454cb0b9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3c74e9af454cb0b9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3c74e9af454cb0b9)]
    fn reference_3c74e9af454cb0b9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3c74e9af454cb0b9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1ebd3a004fe8b183(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1EBD3A004FE8B183,
        GROUP_NAME,
        "count_rust_conflict_depends_on_1ebd3a004fe8b183"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1ebd3a004fe8b183)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1ebd3a004fe8b183)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1ebd3a004fe8b183)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1ebd3a004fe8b183)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1ebd3a004fe8b183)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1ebd3a004fe8b183)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1ebd3a004fe8b183)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1ebd3a004fe8b183)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1ebd3a004fe8b183)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1ebd3a004fe8b183)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1ebd3a004fe8b183)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1ebd3a004fe8b183)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1ebd3a004fe8b183)]
    fn rust_1ebd3a004fe8b183(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1ebd3a004fe8b183"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1ebd3a004fe8b183(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1EBD3A004FE8B183,
        GROUP_NAME,
        "count_rust_conflict_depends_on_1ebd3a004fe8b183"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1ebd3a004fe8b183)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1ebd3a004fe8b183)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1ebd3a004fe8b183)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1ebd3a004fe8b183)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1ebd3a004fe8b183)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1ebd3a004fe8b183)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1ebd3a004fe8b183)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1ebd3a004fe8b183)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1ebd3a004fe8b183)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1ebd3a004fe8b183)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1ebd3a004fe8b183)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1ebd3a004fe8b183)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1ebd3a004fe8b183)]
    fn reference_1ebd3a004fe8b183(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1ebd3a004fe8b183"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_45aad34dfb991a53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_45AAD34DFB991A53,
        GROUP_NAME,
        "count_rust_fact_depends_on_45aad34dfb991a53"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_45aad34dfb991a53)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_45aad34dfb991a53)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_45aad34dfb991a53)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_45aad34dfb991a53)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_45aad34dfb991a53)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_45aad34dfb991a53)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_45aad34dfb991a53)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_45aad34dfb991a53)]
    #[bench::space_run(args = (8usize), setup = setup_rust_45aad34dfb991a53)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_45aad34dfb991a53)]
    #[bench::alternating(args = (10usize), setup = setup_rust_45aad34dfb991a53)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_45aad34dfb991a53)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_45aad34dfb991a53)]
    fn rust_45aad34dfb991a53(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_45aad34dfb991a53"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_45aad34dfb991a53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_45AAD34DFB991A53,
        GROUP_NAME,
        "count_rust_fact_depends_on_45aad34dfb991a53"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_45aad34dfb991a53)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_45aad34dfb991a53)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_45aad34dfb991a53)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_45aad34dfb991a53)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_45aad34dfb991a53)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_45aad34dfb991a53)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_45aad34dfb991a53)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_45aad34dfb991a53)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_45aad34dfb991a53)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_45aad34dfb991a53)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_45aad34dfb991a53)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_45aad34dfb991a53)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_45aad34dfb991a53)]
    fn reference_45aad34dfb991a53(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_45aad34dfb991a53"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_144151580de7ff1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_144151580DE7FF1C,
        GROUP_NAME,
        "count_rust_selecting_144151580de7ff1c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_144151580de7ff1c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_144151580de7ff1c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_144151580de7ff1c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_144151580de7ff1c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_144151580de7ff1c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_144151580de7ff1c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_144151580de7ff1c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_144151580de7ff1c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_144151580de7ff1c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_144151580de7ff1c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_144151580de7ff1c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_144151580de7ff1c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_144151580de7ff1c)]
    fn rust_144151580de7ff1c(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_144151580de7ff1c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_144151580de7ff1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_144151580DE7FF1C,
        GROUP_NAME,
        "count_rust_selecting_144151580de7ff1c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_144151580de7ff1c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_144151580de7ff1c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_144151580de7ff1c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_144151580de7ff1c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_144151580de7ff1c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_144151580de7ff1c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_144151580de7ff1c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_144151580de7ff1c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_144151580de7ff1c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_144151580de7ff1c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_144151580de7ff1c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_144151580de7ff1c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_144151580de7ff1c)]
    fn reference_144151580de7ff1c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_144151580de7ff1c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3821a40d8bc6edab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3821A40D8BC6EDAB, GROUP_NAME, "count_rust_s3_3821a40d8bc6edab")]
    #[bench::empty(args = (0usize), setup = setup_rust_3821a40d8bc6edab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3821a40d8bc6edab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3821a40d8bc6edab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3821a40d8bc6edab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3821a40d8bc6edab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3821a40d8bc6edab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3821a40d8bc6edab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3821a40d8bc6edab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3821a40d8bc6edab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3821a40d8bc6edab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3821a40d8bc6edab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3821a40d8bc6edab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3821a40d8bc6edab)]
    fn rust_3821a40d8bc6edab(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3821a40d8bc6edab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3821a40d8bc6edab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3821A40D8BC6EDAB,
        GROUP_NAME,
        "count_rust_s3_3821a40d8bc6edab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3821a40d8bc6edab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3821a40d8bc6edab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3821a40d8bc6edab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3821a40d8bc6edab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3821a40d8bc6edab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3821a40d8bc6edab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3821a40d8bc6edab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3821a40d8bc6edab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3821a40d8bc6edab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3821a40d8bc6edab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3821a40d8bc6edab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3821a40d8bc6edab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3821a40d8bc6edab)]
    fn reference_3821a40d8bc6edab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3821a40d8bc6edab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1561fc4d200f1124(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1561FC4D200F1124,
        GROUP_NAME,
        "count_rust_pattern_1561fc4d200f1124"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1561fc4d200f1124)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1561fc4d200f1124)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1561fc4d200f1124)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1561fc4d200f1124)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1561fc4d200f1124)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1561fc4d200f1124)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1561fc4d200f1124)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1561fc4d200f1124)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1561fc4d200f1124)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1561fc4d200f1124)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1561fc4d200f1124)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1561fc4d200f1124)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1561fc4d200f1124)]
    fn rust_1561fc4d200f1124(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1561fc4d200f1124"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1561fc4d200f1124(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1561FC4D200F1124,
        GROUP_NAME,
        "count_rust_pattern_1561fc4d200f1124"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1561fc4d200f1124)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1561fc4d200f1124)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1561fc4d200f1124)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1561fc4d200f1124)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1561fc4d200f1124)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1561fc4d200f1124)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1561fc4d200f1124)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1561fc4d200f1124)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1561fc4d200f1124)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1561fc4d200f1124)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1561fc4d200f1124)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1561fc4d200f1124)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1561fc4d200f1124)]
    fn reference_1561fc4d200f1124(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1561fc4d200f1124"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4478657805e5fc34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4478657805E5FC34, GROUP_NAME, "count_rust_s_4478657805e5fc34")]
    #[bench::empty(args = (0usize), setup = setup_rust_4478657805e5fc34)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4478657805e5fc34)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4478657805e5fc34)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4478657805e5fc34)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4478657805e5fc34)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4478657805e5fc34)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4478657805e5fc34)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4478657805e5fc34)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4478657805e5fc34)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4478657805e5fc34)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4478657805e5fc34)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4478657805e5fc34)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4478657805e5fc34)]
    fn rust_4478657805e5fc34(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4478657805e5fc34"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4478657805e5fc34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4478657805E5FC34,
        GROUP_NAME,
        "count_rust_s_4478657805e5fc34"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4478657805e5fc34)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4478657805e5fc34)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4478657805e5fc34)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4478657805e5fc34)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4478657805e5fc34)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4478657805e5fc34)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4478657805e5fc34)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4478657805e5fc34)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4478657805e5fc34)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4478657805e5fc34)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4478657805e5fc34)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4478657805e5fc34)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4478657805e5fc34)]
    fn reference_4478657805e5fc34(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4478657805e5fc34"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_56ae7907605eeca1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_56AE7907605EECA1,
        GROUP_NAME,
        "count_rust_co_authored_by_56ae7907605eeca1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_56ae7907605eeca1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_56ae7907605eeca1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_56ae7907605eeca1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_56ae7907605eeca1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_56ae7907605eeca1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_56ae7907605eeca1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_56ae7907605eeca1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_56ae7907605eeca1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_56ae7907605eeca1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_56ae7907605eeca1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_56ae7907605eeca1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_56ae7907605eeca1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_56ae7907605eeca1)]
    fn rust_56ae7907605eeca1(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_56ae7907605eeca1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_56ae7907605eeca1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_56AE7907605EECA1,
        GROUP_NAME,
        "count_rust_co_authored_by_56ae7907605eeca1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_56ae7907605eeca1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_56ae7907605eeca1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_56ae7907605eeca1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_56ae7907605eeca1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_56ae7907605eeca1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_56ae7907605eeca1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_56ae7907605eeca1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_56ae7907605eeca1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_56ae7907605eeca1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_56ae7907605eeca1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_56ae7907605eeca1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_56ae7907605eeca1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_56ae7907605eeca1)]
    fn reference_56ae7907605eeca1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_56ae7907605eeca1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f9abce59a71a02d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F9ABCE59A71A02D6,
        GROUP_NAME,
        "count_rust_bindmarker_f9abce59a71a02d6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f9abce59a71a02d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f9abce59a71a02d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f9abce59a71a02d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f9abce59a71a02d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f9abce59a71a02d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f9abce59a71a02d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f9abce59a71a02d6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f9abce59a71a02d6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f9abce59a71a02d6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f9abce59a71a02d6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f9abce59a71a02d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f9abce59a71a02d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f9abce59a71a02d6)]
    fn rust_f9abce59a71a02d6(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f9abce59a71a02d6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f9abce59a71a02d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F9ABCE59A71A02D6,
        GROUP_NAME,
        "count_rust_bindmarker_f9abce59a71a02d6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f9abce59a71a02d6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f9abce59a71a02d6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f9abce59a71a02d6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f9abce59a71a02d6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f9abce59a71a02d6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f9abce59a71a02d6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f9abce59a71a02d6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f9abce59a71a02d6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f9abce59a71a02d6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f9abce59a71a02d6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f9abce59a71a02d6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f9abce59a71a02d6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f9abce59a71a02d6)]
    fn reference_f9abce59a71a02d6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f9abce59a71a02d6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d0e0b795f077cb9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D0E0B795F077CB9B,
        GROUP_NAME,
        "count_python_w_s_s_d0e0b795f077cb9b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d0e0b795f077cb9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d0e0b795f077cb9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d0e0b795f077cb9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d0e0b795f077cb9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d0e0b795f077cb9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d0e0b795f077cb9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d0e0b795f077cb9b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d0e0b795f077cb9b)]
    #[bench::space_run(args = (8usize), setup = setup_native_d0e0b795f077cb9b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d0e0b795f077cb9b)]
    #[bench::alternating(args = (10usize), setup = setup_native_d0e0b795f077cb9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d0e0b795f077cb9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d0e0b795f077cb9b)]
    fn native_d0e0b795f077cb9b(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d0e0b795f077cb9b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d0e0b795f077cb9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D0E0B795F077CB9B, GROUP_NAME, "count_rust_w_s_s_d0e0b795f077cb9b")]
    #[bench::empty(args = (0usize), setup = setup_rust_d0e0b795f077cb9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d0e0b795f077cb9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d0e0b795f077cb9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d0e0b795f077cb9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d0e0b795f077cb9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d0e0b795f077cb9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d0e0b795f077cb9b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d0e0b795f077cb9b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d0e0b795f077cb9b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d0e0b795f077cb9b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d0e0b795f077cb9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d0e0b795f077cb9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d0e0b795f077cb9b)]
    fn rust_d0e0b795f077cb9b(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d0e0b795f077cb9b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d0e0b795f077cb9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D0E0B795F077CB9B,
        GROUP_NAME,
        "count_rust_w_s_s_d0e0b795f077cb9b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d0e0b795f077cb9b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d0e0b795f077cb9b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d0e0b795f077cb9b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d0e0b795f077cb9b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d0e0b795f077cb9b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d0e0b795f077cb9b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d0e0b795f077cb9b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d0e0b795f077cb9b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d0e0b795f077cb9b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d0e0b795f077cb9b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d0e0b795f077cb9b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d0e0b795f077cb9b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d0e0b795f077cb9b)]
    fn reference_d0e0b795f077cb9b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d0e0b795f077cb9b"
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
                criterion::BenchmarkId::new(NATIVE_E30AC30CFA5F83E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e30ac30cfa5f83e8(regime);
                    bencher.iter(|| native_e30ac30cfa5f83e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E30AC30CFA5F83E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e30ac30cfa5f83e8(regime);
                    bencher.iter(|| rust_e30ac30cfa5f83e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E30AC30CFA5F83E8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e30ac30cfa5f83e8(regime);
                    bencher.iter(|| reference_e30ac30cfa5f83e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8E9E83DAAE973064.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8e9e83daae973064(regime);
                    bencher.iter(|| rust_8e9e83daae973064(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8E9E83DAAE973064.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8e9e83daae973064(regime);
                    bencher.iter(|| reference_8e9e83daae973064(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D09A2B94311F1F7C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d09a2b94311f1f7c(regime);
                    bencher.iter(|| native_d09a2b94311f1f7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D09A2B94311F1F7C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d09a2b94311f1f7c(regime);
                    bencher.iter(|| rust_d09a2b94311f1f7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D09A2B94311F1F7C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d09a2b94311f1f7c(regime);
                    bencher.iter(|| reference_d09a2b94311f1f7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1B64869089D2E5E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1b64869089d2e5e8(regime);
                    bencher.iter(|| native_1b64869089d2e5e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B64869089D2E5E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b64869089d2e5e8(regime);
                    bencher.iter(|| rust_1b64869089d2e5e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B64869089D2E5E8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b64869089d2e5e8(regime);
                    bencher.iter(|| reference_1b64869089d2e5e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2F0D3F4D25A64E18.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2f0d3f4d25a64e18(regime);
                    bencher.iter(|| rust_2f0d3f4d25a64e18(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F0D3F4D25A64E18.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f0d3f4d25a64e18(regime);
                    bencher.iter(|| reference_2f0d3f4d25a64e18(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_71D91B27E6808093.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_71d91b27e6808093(regime);
                    bencher.iter(|| native_71d91b27e6808093(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_71D91B27E6808093.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_71d91b27e6808093(regime);
                    bencher.iter(|| rust_71d91b27e6808093(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_71D91B27E6808093.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_71d91b27e6808093(regime);
                    bencher.iter(|| reference_71d91b27e6808093(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3992D50C10E68090.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3992d50c10e68090(regime);
                    bencher.iter(|| native_3992d50c10e68090(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3992D50C10E68090.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3992d50c10e68090(regime);
                    bencher.iter(|| rust_3992d50c10e68090(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3992D50C10E68090.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3992d50c10e68090(regime);
                    bencher.iter(|| reference_3992d50c10e68090(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_07C083BF84E8E7C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_07c083bf84e8e7c8(regime);
                    bencher.iter(|| rust_07c083bf84e8e7c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_07C083BF84E8E7C8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_07c083bf84e8e7c8(regime);
                    bencher.iter(|| reference_07c083bf84e8e7c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_97FF29535145CFDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_97ff29535145cfdf(regime);
                    bencher.iter(|| native_97ff29535145cfdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_97FF29535145CFDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_97ff29535145cfdf(regime);
                    bencher.iter(|| rust_97ff29535145cfdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_97FF29535145CFDF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_97ff29535145cfdf(regime);
                    bencher.iter(|| reference_97ff29535145cfdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_91C576FDD94AFF7C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_91c576fdd94aff7c(regime);
                    bencher.iter(|| native_91c576fdd94aff7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_91C576FDD94AFF7C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_91c576fdd94aff7c(regime);
                    bencher.iter(|| rust_91c576fdd94aff7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_91C576FDD94AFF7C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_91c576fdd94aff7c(regime);
                    bencher.iter(|| reference_91c576fdd94aff7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_85FD41842454922E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_85fd41842454922e(regime);
                    bencher.iter(|| native_85fd41842454922e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_85FD41842454922E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_85fd41842454922e(regime);
                    bencher.iter(|| rust_85fd41842454922e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_85FD41842454922E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_85fd41842454922e(regime);
                    bencher.iter(|| reference_85fd41842454922e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E82FF013973CBD99.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e82ff013973cbd99(regime);
                    bencher.iter(|| native_e82ff013973cbd99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E82FF013973CBD99.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e82ff013973cbd99(regime);
                    bencher.iter(|| rust_e82ff013973cbd99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E82FF013973CBD99.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e82ff013973cbd99(regime);
                    bencher.iter(|| reference_e82ff013973cbd99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4830379234958EF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4830379234958ef7(regime);
                    bencher.iter(|| native_4830379234958ef7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4830379234958EF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4830379234958ef7(regime);
                    bencher.iter(|| rust_4830379234958ef7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4830379234958EF7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4830379234958ef7(regime);
                    bencher.iter(|| reference_4830379234958ef7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D082598826CAD524.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d082598826cad524(regime);
                    bencher.iter(|| native_d082598826cad524(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D082598826CAD524.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d082598826cad524(regime);
                    bencher.iter(|| rust_d082598826cad524(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D082598826CAD524.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d082598826cad524(regime);
                    bencher.iter(|| reference_d082598826cad524(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9E9B64B7C1BB8613.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9e9b64b7c1bb8613(regime);
                    bencher.iter(|| native_9e9b64b7c1bb8613(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9E9B64B7C1BB8613.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9e9b64b7c1bb8613(regime);
                    bencher.iter(|| rust_9e9b64b7c1bb8613(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9E9B64B7C1BB8613.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9e9b64b7c1bb8613(regime);
                    bencher.iter(|| reference_9e9b64b7c1bb8613(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EC3ED05D4C714648.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ec3ed05d4c714648(regime);
                    bencher.iter(|| native_ec3ed05d4c714648(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC3ED05D4C714648.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec3ed05d4c714648(regime);
                    bencher.iter(|| rust_ec3ed05d4c714648(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC3ED05D4C714648.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec3ed05d4c714648(regime);
                    bencher.iter(|| reference_ec3ed05d4c714648(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A9BA3CCCA0FA2601.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a9ba3ccca0fa2601(regime);
                    bencher.iter(|| native_a9ba3ccca0fa2601(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A9BA3CCCA0FA2601.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a9ba3ccca0fa2601(regime);
                    bencher.iter(|| rust_a9ba3ccca0fa2601(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A9BA3CCCA0FA2601.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a9ba3ccca0fa2601(regime);
                    bencher.iter(|| reference_a9ba3ccca0fa2601(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_89FCDEA0C91691BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_89fcdea0c91691be(regime);
                    bencher.iter(|| rust_89fcdea0c91691be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_89FCDEA0C91691BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_89fcdea0c91691be(regime);
                    bencher.iter(|| reference_89fcdea0c91691be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_74B0259E5CEE7643.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_74b0259e5cee7643(regime);
                    bencher.iter(|| rust_74b0259e5cee7643(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_74B0259E5CEE7643.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_74b0259e5cee7643(regime);
                    bencher.iter(|| reference_74b0259e5cee7643(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EF5BA05A7693F421.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ef5ba05a7693f421(regime);
                    bencher.iter(|| rust_ef5ba05a7693f421(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EF5BA05A7693F421.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ef5ba05a7693f421(regime);
                    bencher.iter(|| reference_ef5ba05a7693f421(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5DE316C8913E6253.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5de316c8913e6253(regime);
                    bencher.iter(|| native_5de316c8913e6253(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5DE316C8913E6253.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5de316c8913e6253(regime);
                    bencher.iter(|| rust_5de316c8913e6253(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5DE316C8913E6253.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5de316c8913e6253(regime);
                    bencher.iter(|| reference_5de316c8913e6253(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7A74FF00359B3E41.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7a74ff00359b3e41(regime);
                    bencher.iter(|| native_7a74ff00359b3e41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7A74FF00359B3E41.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7a74ff00359b3e41(regime);
                    bencher.iter(|| rust_7a74ff00359b3e41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A74FF00359B3E41.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a74ff00359b3e41(regime);
                    bencher.iter(|| reference_7a74ff00359b3e41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3C74E9AF454CB0B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3c74e9af454cb0b9(regime);
                    bencher.iter(|| rust_3c74e9af454cb0b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3C74E9AF454CB0B9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3c74e9af454cb0b9(regime);
                    bencher.iter(|| reference_3c74e9af454cb0b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1EBD3A004FE8B183.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1ebd3a004fe8b183(regime);
                    bencher.iter(|| rust_1ebd3a004fe8b183(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1EBD3A004FE8B183.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1ebd3a004fe8b183(regime);
                    bencher.iter(|| reference_1ebd3a004fe8b183(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_45AAD34DFB991A53.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_45aad34dfb991a53(regime);
                    bencher.iter(|| rust_45aad34dfb991a53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_45AAD34DFB991A53.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_45aad34dfb991a53(regime);
                    bencher.iter(|| reference_45aad34dfb991a53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_144151580DE7FF1C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_144151580de7ff1c(regime);
                    bencher.iter(|| rust_144151580de7ff1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_144151580DE7FF1C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_144151580de7ff1c(regime);
                    bencher.iter(|| reference_144151580de7ff1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3821A40D8BC6EDAB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3821a40d8bc6edab(regime);
                    bencher.iter(|| rust_3821a40d8bc6edab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3821A40D8BC6EDAB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3821a40d8bc6edab(regime);
                    bencher.iter(|| reference_3821a40d8bc6edab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1561FC4D200F1124.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1561fc4d200f1124(regime);
                    bencher.iter(|| rust_1561fc4d200f1124(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1561FC4D200F1124.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1561fc4d200f1124(regime);
                    bencher.iter(|| reference_1561fc4d200f1124(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4478657805E5FC34.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4478657805e5fc34(regime);
                    bencher.iter(|| rust_4478657805e5fc34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4478657805E5FC34.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4478657805e5fc34(regime);
                    bencher.iter(|| reference_4478657805e5fc34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_56AE7907605EECA1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_56ae7907605eeca1(regime);
                    bencher.iter(|| rust_56ae7907605eeca1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_56AE7907605EECA1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_56ae7907605eeca1(regime);
                    bencher.iter(|| reference_56ae7907605eeca1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F9ABCE59A71A02D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f9abce59a71a02d6(regime);
                    bencher.iter(|| rust_f9abce59a71a02d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F9ABCE59A71A02D6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f9abce59a71a02d6(regime);
                    bencher.iter(|| reference_f9abce59a71a02d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D0E0B795F077CB9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d0e0b795f077cb9b(regime);
                    bencher.iter(|| native_d0e0b795f077cb9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D0E0B795F077CB9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d0e0b795f077cb9b(regime);
                    bencher.iter(|| rust_d0e0b795f077cb9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D0E0B795F077CB9B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d0e0b795f077cb9b(regime);
                    bencher.iter(|| reference_d0e0b795f077cb9b(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_E30AC30CFA5F83E8 , RUST_E30AC30CFA5F83E8 , REFERENCE_E30AC30CFA5F83E8 , RUST_8E9E83DAAE973064 , REFERENCE_8E9E83DAAE973064 , NATIVE_D09A2B94311F1F7C , RUST_D09A2B94311F1F7C , REFERENCE_D09A2B94311F1F7C , NATIVE_1B64869089D2E5E8 , RUST_1B64869089D2E5E8 , REFERENCE_1B64869089D2E5E8 , RUST_2F0D3F4D25A64E18 , REFERENCE_2F0D3F4D25A64E18 , NATIVE_71D91B27E6808093 , RUST_71D91B27E6808093 , REFERENCE_71D91B27E6808093 , NATIVE_3992D50C10E68090 , RUST_3992D50C10E68090 , REFERENCE_3992D50C10E68090 , RUST_07C083BF84E8E7C8 , REFERENCE_07C083BF84E8E7C8 , NATIVE_97FF29535145CFDF , RUST_97FF29535145CFDF , REFERENCE_97FF29535145CFDF , NATIVE_91C576FDD94AFF7C , RUST_91C576FDD94AFF7C , REFERENCE_91C576FDD94AFF7C , NATIVE_85FD41842454922E , RUST_85FD41842454922E , REFERENCE_85FD41842454922E , NATIVE_E82FF013973CBD99 , RUST_E82FF013973CBD99 , REFERENCE_E82FF013973CBD99 , NATIVE_4830379234958EF7 , RUST_4830379234958EF7 , REFERENCE_4830379234958EF7 , NATIVE_D082598826CAD524 , RUST_D082598826CAD524 , REFERENCE_D082598826CAD524 , NATIVE_9E9B64B7C1BB8613 , RUST_9E9B64B7C1BB8613 , REFERENCE_9E9B64B7C1BB8613 , NATIVE_EC3ED05D4C714648 , RUST_EC3ED05D4C714648 , REFERENCE_EC3ED05D4C714648 , NATIVE_A9BA3CCCA0FA2601 , RUST_A9BA3CCCA0FA2601 , REFERENCE_A9BA3CCCA0FA2601 , RUST_89FCDEA0C91691BE , REFERENCE_89FCDEA0C91691BE , RUST_74B0259E5CEE7643 , REFERENCE_74B0259E5CEE7643 , RUST_EF5BA05A7693F421 , REFERENCE_EF5BA05A7693F421 , NATIVE_5DE316C8913E6253 , RUST_5DE316C8913E6253 , REFERENCE_5DE316C8913E6253 , NATIVE_7A74FF00359B3E41 , RUST_7A74FF00359B3E41 , REFERENCE_7A74FF00359B3E41 , RUST_3C74E9AF454CB0B9 , REFERENCE_3C74E9AF454CB0B9 , RUST_1EBD3A004FE8B183 , REFERENCE_1EBD3A004FE8B183 , RUST_45AAD34DFB991A53 , REFERENCE_45AAD34DFB991A53 , RUST_144151580DE7FF1C , REFERENCE_144151580DE7FF1C , RUST_3821A40D8BC6EDAB , REFERENCE_3821A40D8BC6EDAB , RUST_1561FC4D200F1124 , REFERENCE_1561FC4D200F1124 , RUST_4478657805E5FC34 , REFERENCE_4478657805E5FC34 , RUST_56AE7907605EECA1 , REFERENCE_56AE7907605EECA1 , RUST_F9ABCE59A71A02D6 , REFERENCE_F9ABCE59A71A02D6 , NATIVE_D0E0B795F077CB9B , RUST_D0E0B795F077CB9B , REFERENCE_D0E0B795F077CB9B] , } , } ,);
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
