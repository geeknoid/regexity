//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_repeat_unicode_000";
regexity::regex!(Native0, "(\\S+\\s+)", dialect = Python);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(\\S+\\s+)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "([a-zA-Z0-9.-]*:\\d{1,5})", dialect = Python);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "([a-zA-Z0-9.-]*:\\d{1,5})", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(__\\[SCHEMA_([^\\]]+)\\])", dialect = Python);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(__\\[SCHEMA_([^\\]]+)\\])", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(?i)(<video[^>]+>)", dialect = Python);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(?i)(<video[^>]+>)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "(customBC\\.createVideo\\(.+?\\);)",
    dialect = Python
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(customBC\\.createVideo\\(.+?\\);)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "(\\x1b[^m]+m)", dialect = Python);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(\\x1b[^m]+m)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "(\\(.*?\\))", dialect = Python);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(\\(.*?\\))", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "([^\\s]+)", dialect = Python);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "([^\\s]+)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "([\\s\\w\\.{}()*+#:;,/?!~`@$%^&=|<>\\[\\]-]+)",
    dialect = Python
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "([\\s\\w\\.{}()*+#:;,/?!~`@$%^&=|<>\\[\\]-]+)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "([^\\(]+)", dialect = Python);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "([^\\(]+)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "(\\d{1,2})", dialect = Python);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "(\\d{1,2})", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "(\\d{2,4})", dialect = Python);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "(\\d{2,4})", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "([^#:]*#)(.*)", dialect = Python);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "([^#:]*#)(.*)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "(<object[^>]*)(xmlns=\".*?\")", dialect = Python);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "(<object[^>]*)(xmlns=\".*?\")", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "(!\\[[^\\]]*\\]\\()([^) \\t\\r\\n]+)(\\))",
    dialect = Python
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "(!\\[[^\\]]*\\]\\()([^) \\t\\r\\n]+)(\\))",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "(VERSION\\s*=\\s*[\\'\\\"])([^\\\"^\\']+)([\\'\\\"])",
    dialect = Python
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "(VERSION\\s*=\\s*[\\'\\\"])([^\\\"^\\']+)([\\'\\\"])",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "(https?://)([^.]+).elasticmapreduce.([^/]*)",
    dialect = Python
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "(https?://)([^.]+).elasticmapreduce.([^/]*)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "(https?://elasticmapreduce).([^.]+).([^/]*)",
    dialect = Python
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "(https?://elasticmapreduce).([^.]+).([^/]*)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "(?P<prefix>[+-])(?P<hours>[0-9]{2}).(?P<minutes>[0-9]{2})",
    dialect = Python
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "(?P<prefix>[+-])(?P<hours>[0-9]{2}).(?P<minutes>[0-9]{2})",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "([\\(,])\\s*(\\d.*?)\\s*([,\\)])",
    dialect = Python
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "([\\(,])\\s*(\\d.*?)\\s*([,\\)])", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "(P|p)eriod\\[(?P<freq>.+)\\]", dialect = Python);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "(P|p)eriod\\[(?P<freq>.+)\\]", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "(.+?)\\s+(\\S+)\\s+(-?\\d+)\\s+?(\\S*)\\s+(.*)",
    dialect = Python
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "(.+?)\\s+(\\S+)\\s+(-?\\d+)\\s+?(\\S*)\\s+(.*)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "(.+?) \\((.+?)\\)", dialect = Python);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "(.+?) \\((.+?)\\)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "(.+?)\\(\\s*(.*[^\\s]+)\\s*\\)", dialect = Python);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "(.+?)\\(\\s*(.*[^\\s]+)\\s*\\)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "(\\d+)(.*)", dialect = Python);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "(\\d+)(.*)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "(\\w+)[:=][\\s\"]?([^\",]+)\"?", dialect = Python);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "(\\w+)[:=][\\s\"]?([^\",]+)\"?", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "(\\S+)\\s+(\\w+)\\s+(\\d+)\\s+(\\d+).*",
    dialect = Python
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "(\\S+)\\s+(\\w+)\\s+(\\d+)\\s+(\\d+).*",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "(\\w+)\\s+=\\s+(\\w+);(?:\\s+\\/\\/\\s+(.+))",
    dialect = Python
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "(\\w+)\\s+=\\s+(\\w+);(?:\\s+\\/\\/\\s+(.+))",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "(\\S+)\\s*", dialect = Python);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "(\\S+)\\s*", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "(\\w+)\\s*\\(", dialect = Python);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "(\\w+)\\s*\\(", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "(?P<name>[^.]+)(?P<mtls>\\.mtls)?(?P<sandbox>\\.sandbox)?(?P<googledomain>\\.googleapis\\.com)?",
    dialect = Python
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "(?P<name>[^.]+)(?P<mtls>\\.mtls)?(?P<sandbox>\\.sandbox)?(?P<googledomain>\\.googleapis\\.com)?",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "([^\\s,]+),?", dialect = Python);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "([^\\s,]+),?", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2673usize,
        id: "9a93e4e406f2217a",
        pattern: "(\\S+\\s+)",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/terminal/shortcuts/auto_suggest.py#L502",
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
        index: 2547usize,
        id: "d6a809bd07e95347",
        pattern: "([a-zA-Z0-9.-]*:\\d{1,5})",
        engine: "Python re",
        url: "https://github.com/mitmproxy/mitmproxy/blob/2ac5b089d953585c66026a53f678270e094e48e5/mitmproxy/addons/update_alt_svc.py#L12",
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
        index: 2980usize,
        id: "ab34942507278ba9",
        pattern: "(__\\[SCHEMA_([^\\]]+)\\])",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/sql/compiler.py#L8088",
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
        index: 1430usize,
        id: "cc748d04e90afacf",
        pattern: "(?i)(<video[^>]+>)",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/bostonglobe.py#L50",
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
        index: 3035usize,
        id: "1b1b021e478460ff",
        pattern: "(customBC\\.createVideo\\(.+?\\);)",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/brightcove.py#L428",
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
        index: 2871usize,
        id: "2df485053b586d92",
        pattern: "(\\x1b[^m]+m)",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/core/page.py#L50",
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
        index: 2593usize,
        id: "7642d0bcfa7a80ca",
        pattern: "(\\(.*?\\))",
        engine: "Python regex",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/models/deepseek_vl/convert_deepseek_vl_weights_to_hf.py#L138",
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
        index: 15376usize,
        id: "4a1366b5e926ab5a",
        pattern: "([^\\s]+)",
        engine: "Python re",
        url: "https://github.com/Narayan201120/promptops/blob/3e0b002bfa22ec79e006cf943e4103abf69334e9/backend/.venv/Lib/site-packages/prompt_toolkit/document.py#L34",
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
        index: 2431usize,
        id: "d820022ffb8dad45",
        pattern: "([\\s\\w\\.{}()*+#:;,/?!~`@$%^&=|<>\\[\\]-]+)",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/distlib/util.py#L51",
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
        index: 2508usize,
        id: "eccb3d6e840d3cf9",
        pattern: "([^\\(]+)",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/dialects/postgresql/base.py#L5819",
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
        index: 2776usize,
        id: "323282517cca10ef",
        pattern: "(\\d{1,2})",
        engine: "Python re",
        url: "https://github.com/aio-libs/aiohttp/blob/eb38b3cad06db0111bcfc637fae5bc6dfaa88ae9/aiohttp/cookiejar.py#L56",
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
        index: 2785usize,
        id: "3bd9c538b5cc861c",
        pattern: "(\\d{2,4})",
        engine: "Python re",
        url: "https://github.com/aio-libs/aiohttp/blob/eb38b3cad06db0111bcfc637fae5bc6dfaa88ae9/aiohttp/cookiejar.py#L63",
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
        index: 2463usize,
        id: "4a7eea18b08d0597",
        pattern: "([^#:]*#)(.*)",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/builders/_epub_base.py#L87",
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
        index: 806usize,
        id: "3deec61fc73ae76a",
        pattern: "(<object[^>]*)(xmlns=\".*?\")",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/brightcove.py#L313",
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
        index: 14951usize,
        id: "276c7b4f79549139",
        pattern: "(!\\[[^\\]]*\\]\\()([^) \\t\\r\\n]+)(\\))",
        engine: "Python re",
        url: "https://github.com/SigProfilerSuite/SigProfilerMatrixGenerator/blob/c790cd11f3e3b652552111048d3202008bf0afc1/mkdocs_hooks.py#L10",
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
        index: 2223usize,
        id: "ba17f343c58f3cd7",
        pattern: "(VERSION\\s*=\\s*[\\'\\\"])([^\\\"^\\']+)([\\'\\\"])",
        engine: "Python re",
        url: "https://github.com/pydantic/pydantic/blob/952c239fadf1f64e5d29cbf15d1696548d8ac53c/release/prepare.py#L30",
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
        index: 3076usize,
        id: "d33c67a61c207883",
        pattern: "(https?://)([^.]+).elasticmapreduce.([^/]*)",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/customizations/emr/createdefaultroles.py#L97",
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
        index: 3077usize,
        id: "417a52987ef90021",
        pattern: "(https?://elasticmapreduce).([^.]+).([^/]*)",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/customizations/emr/createdefaultroles.py#L102",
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
        index: 1413usize,
        id: "d4032912169232d7",
        pattern: "(?P<prefix>[+-])(?P<hours>[0-9]{2}).(?P<minutes>[0-9]{2})",
        engine: "Python re",
        url: "https://github.com/celery/celery/blob/8d2bccca0478cad48f31a75eaebc0ce389f65425/celery/utils/iso8601.py#L48",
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
        index: 2396usize,
        id: "31e628241e639d04",
        pattern: "([\\(,])\\s*(\\d.*?)\\s*([,\\)])",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/pkg_resources/__init__.py#L3352",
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
        index: 2110usize,
        id: "3f93300af66c88ec",
        pattern: "(P|p)eriod\\[(?P<freq>.+)\\]",
        engine: "Python re",
        url: "https://github.com/pandas-dev/pandas/blob/6eba694f5d8555717aea3acca35869537ba4856b/pandas/core/dtypes/dtypes.py#L1042",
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
        index: 727usize,
        id: "8b852a89d7820dab",
        pattern: "(.+?)\\s+(\\S+)\\s+(-?\\d+)\\s+?(\\S*)\\s+(.*)",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/util/inventory.py#L115",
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
        index: 720usize,
        id: "d9440ecdc9e061f0",
        pattern: "(.+?) \\((.+?)\\)",
        engine: "Python re",
        url: "https://github.com/python-poetry/poetry/blob/5370f1397073fb885f2ad80816d03fc07c81c978/src/poetry/puzzle/provider.py#L879",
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
        index: 724usize,
        id: "6d3a5c2f3aaf9188",
        pattern: "(.+?)\\(\\s*(.*[^\\s]+)\\s*\\)",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/ext/napoleon/docstring.py#L29",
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
        index: 2727usize,
        id: "c328a9f4e0e39848",
        pattern: "(\\d+)(.*)",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/packaging/utils.py#L76",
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
        index: 15546usize,
        id: "ec9b9bfad036793e",
        pattern: "(\\w+)[:=][\\s\"]?([^\",]+)\"?",
        engine: "Python re",
        url: "https://github.com/userver-framework/userver/blob/1aa4107018017c157bbd88230b8895fbb02194f5/samples/digest_auth_service/tests/auth_utils.py#L7",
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
        index: 2666usize,
        id: "62e3f6f5a732a239",
        pattern: "(\\S+)\\s+(\\w+)\\s+(\\d+)\\s+(\\d+).*",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/facts/hardware/aix.py#L211",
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
        index: 15009usize,
        id: "e4ccfbb9df4d6973",
        pattern: "(\\w+)\\s+=\\s+(\\w+);(?:\\s+\\/\\/\\s+(.+))",
        engine: "Python re",
        url: "https://github.com/crowded-street/3s-decomp/blob/be9b9bc69dc19822a8eca9ce3e72ba560d5a3835/tools/analyze_xmap.py#L38",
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
        index: 2663usize,
        id: "3c378e6163b4849b",
        pattern: "(\\S+)\\s*",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/distlib/util.py#L50",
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
        index: 2867usize,
        id: "68b07abdcf982bab",
        pattern: "(\\w+)\\s*\\(",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/_core/code_generators/genapi.py#L282",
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
        index: 15077usize,
        id: "9ad202e4e0342386",
        pattern: "(?P<name>[^.]+)(?P<mtls>\\.mtls)?(?P<sandbox>\\.sandbox)?(?P<googledomain>\\.googleapis\\.com)?",
        engine: "Python re",
        url: "https://github.com/googleapis/google-cloud-python/blob/1434df19286e3d8593a62d0386286de34e1ac60a/preview-packages/google-cloud-compute/google/cloud/compute_v1/services/firewalls/client.py#L124",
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
        index: 2525usize,
        id: "731464a19e23d1d5",
        pattern: "([^\\s,]+),?",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/dialects/postgresql/array.py#L531",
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
    fn setup_native_9a93e4e406f2217a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9A93E4E406F2217A,
        GROUP_NAME,
        "count_python_s_s_9a93e4e406f2217a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9a93e4e406f2217a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9a93e4e406f2217a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9a93e4e406f2217a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9a93e4e406f2217a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9a93e4e406f2217a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9a93e4e406f2217a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9a93e4e406f2217a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9a93e4e406f2217a)]
    #[bench::space_run(args = (8usize), setup = setup_native_9a93e4e406f2217a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9a93e4e406f2217a)]
    #[bench::alternating(args = (10usize), setup = setup_native_9a93e4e406f2217a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9a93e4e406f2217a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9a93e4e406f2217a)]
    fn native_9a93e4e406f2217a(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9a93e4e406f2217a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9a93e4e406f2217a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9A93E4E406F2217A, GROUP_NAME, "count_rust_s_s_9a93e4e406f2217a")]
    #[bench::empty(args = (0usize), setup = setup_rust_9a93e4e406f2217a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9a93e4e406f2217a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9a93e4e406f2217a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9a93e4e406f2217a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9a93e4e406f2217a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9a93e4e406f2217a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9a93e4e406f2217a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9a93e4e406f2217a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9a93e4e406f2217a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9a93e4e406f2217a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9a93e4e406f2217a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9a93e4e406f2217a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9a93e4e406f2217a)]
    fn rust_9a93e4e406f2217a(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9a93e4e406f2217a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9a93e4e406f2217a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9A93E4E406F2217A,
        GROUP_NAME,
        "count_rust_s_s_9a93e4e406f2217a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9a93e4e406f2217a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9a93e4e406f2217a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9a93e4e406f2217a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9a93e4e406f2217a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9a93e4e406f2217a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9a93e4e406f2217a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9a93e4e406f2217a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9a93e4e406f2217a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9a93e4e406f2217a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9a93e4e406f2217a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9a93e4e406f2217a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9a93e4e406f2217a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9a93e4e406f2217a)]
    fn reference_9a93e4e406f2217a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9a93e4e406f2217a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d6a809bd07e95347(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D6A809BD07E95347,
        GROUP_NAME,
        "count_python_a_za_z0_9_d6a809bd07e95347"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d6a809bd07e95347)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d6a809bd07e95347)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d6a809bd07e95347)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d6a809bd07e95347)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d6a809bd07e95347)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d6a809bd07e95347)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d6a809bd07e95347)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d6a809bd07e95347)]
    #[bench::space_run(args = (8usize), setup = setup_native_d6a809bd07e95347)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d6a809bd07e95347)]
    #[bench::alternating(args = (10usize), setup = setup_native_d6a809bd07e95347)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d6a809bd07e95347)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d6a809bd07e95347)]
    fn native_d6a809bd07e95347(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d6a809bd07e95347"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d6a809bd07e95347(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D6A809BD07E95347,
        GROUP_NAME,
        "count_rust_a_za_z0_9_d6a809bd07e95347"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d6a809bd07e95347)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d6a809bd07e95347)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d6a809bd07e95347)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d6a809bd07e95347)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d6a809bd07e95347)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d6a809bd07e95347)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d6a809bd07e95347)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d6a809bd07e95347)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d6a809bd07e95347)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d6a809bd07e95347)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d6a809bd07e95347)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d6a809bd07e95347)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d6a809bd07e95347)]
    fn rust_d6a809bd07e95347(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d6a809bd07e95347"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d6a809bd07e95347(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D6A809BD07E95347,
        GROUP_NAME,
        "count_rust_a_za_z0_9_d6a809bd07e95347"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d6a809bd07e95347)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d6a809bd07e95347)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d6a809bd07e95347)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d6a809bd07e95347)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d6a809bd07e95347)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d6a809bd07e95347)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d6a809bd07e95347)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d6a809bd07e95347)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d6a809bd07e95347)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d6a809bd07e95347)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d6a809bd07e95347)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d6a809bd07e95347)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d6a809bd07e95347)]
    fn reference_d6a809bd07e95347(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d6a809bd07e95347"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ab34942507278ba9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AB34942507278BA9,
        GROUP_NAME,
        "count_rust_schema_ab34942507278ba9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ab34942507278ba9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ab34942507278ba9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ab34942507278ba9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ab34942507278ba9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ab34942507278ba9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ab34942507278ba9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ab34942507278ba9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ab34942507278ba9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ab34942507278ba9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ab34942507278ba9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ab34942507278ba9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ab34942507278ba9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ab34942507278ba9)]
    fn rust_ab34942507278ba9(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ab34942507278ba9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ab34942507278ba9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AB34942507278BA9,
        GROUP_NAME,
        "count_rust_schema_ab34942507278ba9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ab34942507278ba9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ab34942507278ba9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ab34942507278ba9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ab34942507278ba9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ab34942507278ba9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ab34942507278ba9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ab34942507278ba9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ab34942507278ba9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ab34942507278ba9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ab34942507278ba9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ab34942507278ba9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ab34942507278ba9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ab34942507278ba9)]
    fn reference_ab34942507278ba9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ab34942507278ba9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc748d04e90afacf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CC748D04E90AFACF,
        GROUP_NAME,
        "count_rust_i_video_cc748d04e90afacf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cc748d04e90afacf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc748d04e90afacf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc748d04e90afacf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc748d04e90afacf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc748d04e90afacf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc748d04e90afacf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc748d04e90afacf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc748d04e90afacf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc748d04e90afacf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc748d04e90afacf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc748d04e90afacf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc748d04e90afacf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc748d04e90afacf)]
    fn rust_cc748d04e90afacf(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc748d04e90afacf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc748d04e90afacf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC748D04E90AFACF,
        GROUP_NAME,
        "count_rust_i_video_cc748d04e90afacf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc748d04e90afacf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc748d04e90afacf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc748d04e90afacf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc748d04e90afacf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc748d04e90afacf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc748d04e90afacf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc748d04e90afacf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc748d04e90afacf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc748d04e90afacf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc748d04e90afacf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc748d04e90afacf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc748d04e90afacf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc748d04e90afacf)]
    fn reference_cc748d04e90afacf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc748d04e90afacf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b1b021e478460ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1B1B021E478460FF,
        GROUP_NAME,
        "count_rust_custombc_createvideo_1b1b021e478460ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1b1b021e478460ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b1b021e478460ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b1b021e478460ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b1b021e478460ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b1b021e478460ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b1b021e478460ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b1b021e478460ff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b1b021e478460ff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b1b021e478460ff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b1b021e478460ff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b1b021e478460ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b1b021e478460ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b1b021e478460ff)]
    fn rust_1b1b021e478460ff(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b1b021e478460ff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b1b021e478460ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B1B021E478460FF,
        GROUP_NAME,
        "count_rust_custombc_createvideo_1b1b021e478460ff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b1b021e478460ff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b1b021e478460ff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b1b021e478460ff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b1b021e478460ff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b1b021e478460ff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b1b021e478460ff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b1b021e478460ff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b1b021e478460ff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b1b021e478460ff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b1b021e478460ff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b1b021e478460ff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b1b021e478460ff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b1b021e478460ff)]
    fn reference_1b1b021e478460ff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b1b021e478460ff"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2df485053b586d92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2DF485053B586D92,
        GROUP_NAME,
        "count_python_x1b_m_m_2df485053b586d92"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2df485053b586d92)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2df485053b586d92)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2df485053b586d92)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2df485053b586d92)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2df485053b586d92)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2df485053b586d92)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2df485053b586d92)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2df485053b586d92)]
    #[bench::space_run(args = (8usize), setup = setup_native_2df485053b586d92)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2df485053b586d92)]
    #[bench::alternating(args = (10usize), setup = setup_native_2df485053b586d92)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2df485053b586d92)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2df485053b586d92)]
    fn native_2df485053b586d92(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2df485053b586d92"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2df485053b586d92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2DF485053B586D92,
        GROUP_NAME,
        "count_rust_x1b_m_m_2df485053b586d92"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2df485053b586d92)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2df485053b586d92)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2df485053b586d92)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2df485053b586d92)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2df485053b586d92)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2df485053b586d92)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2df485053b586d92)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2df485053b586d92)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2df485053b586d92)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2df485053b586d92)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2df485053b586d92)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2df485053b586d92)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2df485053b586d92)]
    fn rust_2df485053b586d92(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2df485053b586d92"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2df485053b586d92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2DF485053B586D92,
        GROUP_NAME,
        "count_rust_x1b_m_m_2df485053b586d92"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2df485053b586d92)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2df485053b586d92)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2df485053b586d92)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2df485053b586d92)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2df485053b586d92)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2df485053b586d92)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2df485053b586d92)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2df485053b586d92)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2df485053b586d92)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2df485053b586d92)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2df485053b586d92)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2df485053b586d92)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2df485053b586d92)]
    fn reference_2df485053b586d92(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2df485053b586d92"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7642d0bcfa7a80ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7642D0BCFA7A80CA,
        GROUP_NAME,
        "count_python_pattern_7642d0bcfa7a80ca"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7642d0bcfa7a80ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7642d0bcfa7a80ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7642d0bcfa7a80ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7642d0bcfa7a80ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7642d0bcfa7a80ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7642d0bcfa7a80ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7642d0bcfa7a80ca)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7642d0bcfa7a80ca)]
    #[bench::space_run(args = (8usize), setup = setup_native_7642d0bcfa7a80ca)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7642d0bcfa7a80ca)]
    #[bench::alternating(args = (10usize), setup = setup_native_7642d0bcfa7a80ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7642d0bcfa7a80ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7642d0bcfa7a80ca)]
    fn native_7642d0bcfa7a80ca(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7642d0bcfa7a80ca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7642d0bcfa7a80ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7642D0BCFA7A80CA,
        GROUP_NAME,
        "count_rust_pattern_7642d0bcfa7a80ca"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7642d0bcfa7a80ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7642d0bcfa7a80ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7642d0bcfa7a80ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7642d0bcfa7a80ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7642d0bcfa7a80ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7642d0bcfa7a80ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7642d0bcfa7a80ca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7642d0bcfa7a80ca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7642d0bcfa7a80ca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7642d0bcfa7a80ca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7642d0bcfa7a80ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7642d0bcfa7a80ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7642d0bcfa7a80ca)]
    fn rust_7642d0bcfa7a80ca(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7642d0bcfa7a80ca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7642d0bcfa7a80ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7642D0BCFA7A80CA,
        GROUP_NAME,
        "count_rust_pattern_7642d0bcfa7a80ca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7642d0bcfa7a80ca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7642d0bcfa7a80ca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7642d0bcfa7a80ca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7642d0bcfa7a80ca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7642d0bcfa7a80ca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7642d0bcfa7a80ca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7642d0bcfa7a80ca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7642d0bcfa7a80ca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7642d0bcfa7a80ca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7642d0bcfa7a80ca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7642d0bcfa7a80ca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7642d0bcfa7a80ca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7642d0bcfa7a80ca)]
    fn reference_7642d0bcfa7a80ca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7642d0bcfa7a80ca"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4a1366b5e926ab5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_4A1366B5E926AB5A, GROUP_NAME, "count_python_s_4a1366b5e926ab5a")]
    #[bench::empty(args = (0usize), setup = setup_native_4a1366b5e926ab5a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4a1366b5e926ab5a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4a1366b5e926ab5a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4a1366b5e926ab5a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4a1366b5e926ab5a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4a1366b5e926ab5a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4a1366b5e926ab5a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4a1366b5e926ab5a)]
    #[bench::space_run(args = (8usize), setup = setup_native_4a1366b5e926ab5a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4a1366b5e926ab5a)]
    #[bench::alternating(args = (10usize), setup = setup_native_4a1366b5e926ab5a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4a1366b5e926ab5a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4a1366b5e926ab5a)]
    fn native_4a1366b5e926ab5a(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4a1366b5e926ab5a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4a1366b5e926ab5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4A1366B5E926AB5A, GROUP_NAME, "count_rust_s_4a1366b5e926ab5a")]
    #[bench::empty(args = (0usize), setup = setup_rust_4a1366b5e926ab5a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4a1366b5e926ab5a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4a1366b5e926ab5a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4a1366b5e926ab5a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4a1366b5e926ab5a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4a1366b5e926ab5a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4a1366b5e926ab5a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4a1366b5e926ab5a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4a1366b5e926ab5a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4a1366b5e926ab5a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4a1366b5e926ab5a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4a1366b5e926ab5a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4a1366b5e926ab5a)]
    fn rust_4a1366b5e926ab5a(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4a1366b5e926ab5a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4a1366b5e926ab5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4A1366B5E926AB5A,
        GROUP_NAME,
        "count_rust_s_4a1366b5e926ab5a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4a1366b5e926ab5a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4a1366b5e926ab5a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4a1366b5e926ab5a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4a1366b5e926ab5a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4a1366b5e926ab5a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4a1366b5e926ab5a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4a1366b5e926ab5a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4a1366b5e926ab5a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4a1366b5e926ab5a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4a1366b5e926ab5a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4a1366b5e926ab5a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4a1366b5e926ab5a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4a1366b5e926ab5a)]
    fn reference_4a1366b5e926ab5a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4a1366b5e926ab5a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d820022ffb8dad45(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D820022FFB8DAD45,
        GROUP_NAME,
        "count_python_s_w_d820022ffb8dad45"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d820022ffb8dad45)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d820022ffb8dad45)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d820022ffb8dad45)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d820022ffb8dad45)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d820022ffb8dad45)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d820022ffb8dad45)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d820022ffb8dad45)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d820022ffb8dad45)]
    #[bench::space_run(args = (8usize), setup = setup_native_d820022ffb8dad45)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d820022ffb8dad45)]
    #[bench::alternating(args = (10usize), setup = setup_native_d820022ffb8dad45)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d820022ffb8dad45)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d820022ffb8dad45)]
    fn native_d820022ffb8dad45(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d820022ffb8dad45"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d820022ffb8dad45(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D820022FFB8DAD45, GROUP_NAME, "count_rust_s_w_d820022ffb8dad45")]
    #[bench::empty(args = (0usize), setup = setup_rust_d820022ffb8dad45)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d820022ffb8dad45)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d820022ffb8dad45)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d820022ffb8dad45)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d820022ffb8dad45)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d820022ffb8dad45)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d820022ffb8dad45)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d820022ffb8dad45)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d820022ffb8dad45)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d820022ffb8dad45)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d820022ffb8dad45)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d820022ffb8dad45)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d820022ffb8dad45)]
    fn rust_d820022ffb8dad45(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d820022ffb8dad45"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d820022ffb8dad45(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D820022FFB8DAD45,
        GROUP_NAME,
        "count_rust_s_w_d820022ffb8dad45"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d820022ffb8dad45)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d820022ffb8dad45)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d820022ffb8dad45)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d820022ffb8dad45)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d820022ffb8dad45)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d820022ffb8dad45)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d820022ffb8dad45)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d820022ffb8dad45)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d820022ffb8dad45)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d820022ffb8dad45)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d820022ffb8dad45)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d820022ffb8dad45)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d820022ffb8dad45)]
    fn reference_d820022ffb8dad45(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d820022ffb8dad45"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eccb3d6e840d3cf9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ECCB3D6E840D3CF9,
        GROUP_NAME,
        "count_python_pattern_eccb3d6e840d3cf9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eccb3d6e840d3cf9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eccb3d6e840d3cf9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eccb3d6e840d3cf9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eccb3d6e840d3cf9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eccb3d6e840d3cf9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eccb3d6e840d3cf9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eccb3d6e840d3cf9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eccb3d6e840d3cf9)]
    #[bench::space_run(args = (8usize), setup = setup_native_eccb3d6e840d3cf9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eccb3d6e840d3cf9)]
    #[bench::alternating(args = (10usize), setup = setup_native_eccb3d6e840d3cf9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eccb3d6e840d3cf9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eccb3d6e840d3cf9)]
    fn native_eccb3d6e840d3cf9(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eccb3d6e840d3cf9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eccb3d6e840d3cf9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ECCB3D6E840D3CF9,
        GROUP_NAME,
        "count_rust_pattern_eccb3d6e840d3cf9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eccb3d6e840d3cf9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eccb3d6e840d3cf9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eccb3d6e840d3cf9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eccb3d6e840d3cf9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eccb3d6e840d3cf9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eccb3d6e840d3cf9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eccb3d6e840d3cf9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eccb3d6e840d3cf9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eccb3d6e840d3cf9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eccb3d6e840d3cf9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eccb3d6e840d3cf9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eccb3d6e840d3cf9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eccb3d6e840d3cf9)]
    fn rust_eccb3d6e840d3cf9(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eccb3d6e840d3cf9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eccb3d6e840d3cf9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ECCB3D6E840D3CF9,
        GROUP_NAME,
        "count_rust_pattern_eccb3d6e840d3cf9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eccb3d6e840d3cf9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eccb3d6e840d3cf9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eccb3d6e840d3cf9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eccb3d6e840d3cf9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eccb3d6e840d3cf9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eccb3d6e840d3cf9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eccb3d6e840d3cf9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eccb3d6e840d3cf9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eccb3d6e840d3cf9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eccb3d6e840d3cf9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eccb3d6e840d3cf9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eccb3d6e840d3cf9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eccb3d6e840d3cf9)]
    fn reference_eccb3d6e840d3cf9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eccb3d6e840d3cf9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_323282517cca10ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_323282517CCA10EF,
        GROUP_NAME,
        "count_python_d_1_2_323282517cca10ef"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_323282517cca10ef)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_323282517cca10ef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_323282517cca10ef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_323282517cca10ef)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_323282517cca10ef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_323282517cca10ef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_323282517cca10ef)]
    #[bench::zero_run(args = (7usize), setup = setup_native_323282517cca10ef)]
    #[bench::space_run(args = (8usize), setup = setup_native_323282517cca10ef)]
    #[bench::newline_run(args = (9usize), setup = setup_native_323282517cca10ef)]
    #[bench::alternating(args = (10usize), setup = setup_native_323282517cca10ef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_323282517cca10ef)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_323282517cca10ef)]
    fn native_323282517cca10ef(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_323282517cca10ef"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_323282517cca10ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_323282517CCA10EF, GROUP_NAME, "count_rust_d_1_2_323282517cca10ef")]
    #[bench::empty(args = (0usize), setup = setup_rust_323282517cca10ef)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_323282517cca10ef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_323282517cca10ef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_323282517cca10ef)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_323282517cca10ef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_323282517cca10ef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_323282517cca10ef)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_323282517cca10ef)]
    #[bench::space_run(args = (8usize), setup = setup_rust_323282517cca10ef)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_323282517cca10ef)]
    #[bench::alternating(args = (10usize), setup = setup_rust_323282517cca10ef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_323282517cca10ef)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_323282517cca10ef)]
    fn rust_323282517cca10ef(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_323282517cca10ef"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_323282517cca10ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_323282517CCA10EF,
        GROUP_NAME,
        "count_rust_d_1_2_323282517cca10ef"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_323282517cca10ef)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_323282517cca10ef)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_323282517cca10ef)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_323282517cca10ef)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_323282517cca10ef)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_323282517cca10ef)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_323282517cca10ef)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_323282517cca10ef)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_323282517cca10ef)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_323282517cca10ef)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_323282517cca10ef)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_323282517cca10ef)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_323282517cca10ef)]
    fn reference_323282517cca10ef(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_323282517cca10ef"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3bd9c538b5cc861c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3BD9C538B5CC861C,
        GROUP_NAME,
        "count_python_d_2_4_3bd9c538b5cc861c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3bd9c538b5cc861c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3bd9c538b5cc861c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3bd9c538b5cc861c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3bd9c538b5cc861c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3bd9c538b5cc861c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3bd9c538b5cc861c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3bd9c538b5cc861c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3bd9c538b5cc861c)]
    #[bench::space_run(args = (8usize), setup = setup_native_3bd9c538b5cc861c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3bd9c538b5cc861c)]
    #[bench::alternating(args = (10usize), setup = setup_native_3bd9c538b5cc861c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3bd9c538b5cc861c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3bd9c538b5cc861c)]
    fn native_3bd9c538b5cc861c(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3bd9c538b5cc861c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3bd9c538b5cc861c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3BD9C538B5CC861C, GROUP_NAME, "count_rust_d_2_4_3bd9c538b5cc861c")]
    #[bench::empty(args = (0usize), setup = setup_rust_3bd9c538b5cc861c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3bd9c538b5cc861c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3bd9c538b5cc861c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3bd9c538b5cc861c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3bd9c538b5cc861c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3bd9c538b5cc861c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3bd9c538b5cc861c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3bd9c538b5cc861c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3bd9c538b5cc861c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3bd9c538b5cc861c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3bd9c538b5cc861c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3bd9c538b5cc861c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3bd9c538b5cc861c)]
    fn rust_3bd9c538b5cc861c(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3bd9c538b5cc861c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3bd9c538b5cc861c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3BD9C538B5CC861C,
        GROUP_NAME,
        "count_rust_d_2_4_3bd9c538b5cc861c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3bd9c538b5cc861c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3bd9c538b5cc861c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3bd9c538b5cc861c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3bd9c538b5cc861c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3bd9c538b5cc861c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3bd9c538b5cc861c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3bd9c538b5cc861c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3bd9c538b5cc861c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3bd9c538b5cc861c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3bd9c538b5cc861c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3bd9c538b5cc861c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3bd9c538b5cc861c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3bd9c538b5cc861c)]
    fn reference_3bd9c538b5cc861c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3bd9c538b5cc861c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4a7eea18b08d0597(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4A7EEA18B08D0597,
        GROUP_NAME,
        "count_python_pattern_4a7eea18b08d0597"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4a7eea18b08d0597)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4a7eea18b08d0597)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4a7eea18b08d0597)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4a7eea18b08d0597)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4a7eea18b08d0597)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4a7eea18b08d0597)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4a7eea18b08d0597)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4a7eea18b08d0597)]
    #[bench::space_run(args = (8usize), setup = setup_native_4a7eea18b08d0597)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4a7eea18b08d0597)]
    #[bench::alternating(args = (10usize), setup = setup_native_4a7eea18b08d0597)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4a7eea18b08d0597)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4a7eea18b08d0597)]
    fn native_4a7eea18b08d0597(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4a7eea18b08d0597"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4a7eea18b08d0597(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4A7EEA18B08D0597,
        GROUP_NAME,
        "count_rust_pattern_4a7eea18b08d0597"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4a7eea18b08d0597)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4a7eea18b08d0597)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4a7eea18b08d0597)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4a7eea18b08d0597)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4a7eea18b08d0597)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4a7eea18b08d0597)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4a7eea18b08d0597)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4a7eea18b08d0597)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4a7eea18b08d0597)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4a7eea18b08d0597)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4a7eea18b08d0597)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4a7eea18b08d0597)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4a7eea18b08d0597)]
    fn rust_4a7eea18b08d0597(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4a7eea18b08d0597"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4a7eea18b08d0597(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4A7EEA18B08D0597,
        GROUP_NAME,
        "count_rust_pattern_4a7eea18b08d0597"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4a7eea18b08d0597)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4a7eea18b08d0597)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4a7eea18b08d0597)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4a7eea18b08d0597)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4a7eea18b08d0597)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4a7eea18b08d0597)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4a7eea18b08d0597)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4a7eea18b08d0597)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4a7eea18b08d0597)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4a7eea18b08d0597)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4a7eea18b08d0597)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4a7eea18b08d0597)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4a7eea18b08d0597)]
    fn reference_4a7eea18b08d0597(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4a7eea18b08d0597"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3deec61fc73ae76a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3DEEC61FC73AE76A,
        GROUP_NAME,
        "count_python_object_xmlns_3deec61fc73ae76a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3deec61fc73ae76a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3deec61fc73ae76a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3deec61fc73ae76a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3deec61fc73ae76a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3deec61fc73ae76a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3deec61fc73ae76a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3deec61fc73ae76a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3deec61fc73ae76a)]
    #[bench::space_run(args = (8usize), setup = setup_native_3deec61fc73ae76a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3deec61fc73ae76a)]
    #[bench::alternating(args = (10usize), setup = setup_native_3deec61fc73ae76a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3deec61fc73ae76a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3deec61fc73ae76a)]
    fn native_3deec61fc73ae76a(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3deec61fc73ae76a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3deec61fc73ae76a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3DEEC61FC73AE76A,
        GROUP_NAME,
        "count_rust_object_xmlns_3deec61fc73ae76a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3deec61fc73ae76a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3deec61fc73ae76a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3deec61fc73ae76a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3deec61fc73ae76a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3deec61fc73ae76a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3deec61fc73ae76a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3deec61fc73ae76a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3deec61fc73ae76a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3deec61fc73ae76a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3deec61fc73ae76a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3deec61fc73ae76a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3deec61fc73ae76a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3deec61fc73ae76a)]
    fn rust_3deec61fc73ae76a(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3deec61fc73ae76a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3deec61fc73ae76a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3DEEC61FC73AE76A,
        GROUP_NAME,
        "count_rust_object_xmlns_3deec61fc73ae76a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3deec61fc73ae76a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3deec61fc73ae76a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3deec61fc73ae76a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3deec61fc73ae76a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3deec61fc73ae76a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3deec61fc73ae76a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3deec61fc73ae76a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3deec61fc73ae76a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3deec61fc73ae76a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3deec61fc73ae76a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3deec61fc73ae76a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3deec61fc73ae76a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3deec61fc73ae76a)]
    fn reference_3deec61fc73ae76a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3deec61fc73ae76a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_276c7b4f79549139(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_276C7B4F79549139, GROUP_NAME, "count_rust_t_r_n_276c7b4f79549139")]
    #[bench::empty(args = (0usize), setup = setup_rust_276c7b4f79549139)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_276c7b4f79549139)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_276c7b4f79549139)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_276c7b4f79549139)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_276c7b4f79549139)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_276c7b4f79549139)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_276c7b4f79549139)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_276c7b4f79549139)]
    #[bench::space_run(args = (8usize), setup = setup_rust_276c7b4f79549139)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_276c7b4f79549139)]
    #[bench::alternating(args = (10usize), setup = setup_rust_276c7b4f79549139)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_276c7b4f79549139)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_276c7b4f79549139)]
    fn rust_276c7b4f79549139(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_276c7b4f79549139"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_276c7b4f79549139(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_276C7B4F79549139,
        GROUP_NAME,
        "count_rust_t_r_n_276c7b4f79549139"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_276c7b4f79549139)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_276c7b4f79549139)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_276c7b4f79549139)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_276c7b4f79549139)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_276c7b4f79549139)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_276c7b4f79549139)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_276c7b4f79549139)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_276c7b4f79549139)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_276c7b4f79549139)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_276c7b4f79549139)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_276c7b4f79549139)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_276c7b4f79549139)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_276c7b4f79549139)]
    fn reference_276c7b4f79549139(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_276c7b4f79549139"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ba17f343c58f3cd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BA17F343C58F3CD7,
        GROUP_NAME,
        "count_python_version_s_s_ba17f343c58f3cd7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ba17f343c58f3cd7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ba17f343c58f3cd7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ba17f343c58f3cd7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ba17f343c58f3cd7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ba17f343c58f3cd7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ba17f343c58f3cd7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ba17f343c58f3cd7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ba17f343c58f3cd7)]
    #[bench::space_run(args = (8usize), setup = setup_native_ba17f343c58f3cd7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ba17f343c58f3cd7)]
    #[bench::alternating(args = (10usize), setup = setup_native_ba17f343c58f3cd7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ba17f343c58f3cd7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ba17f343c58f3cd7)]
    fn native_ba17f343c58f3cd7(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ba17f343c58f3cd7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ba17f343c58f3cd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BA17F343C58F3CD7,
        GROUP_NAME,
        "count_rust_version_s_s_ba17f343c58f3cd7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ba17f343c58f3cd7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ba17f343c58f3cd7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ba17f343c58f3cd7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ba17f343c58f3cd7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ba17f343c58f3cd7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ba17f343c58f3cd7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ba17f343c58f3cd7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ba17f343c58f3cd7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ba17f343c58f3cd7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ba17f343c58f3cd7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ba17f343c58f3cd7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ba17f343c58f3cd7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ba17f343c58f3cd7)]
    fn rust_ba17f343c58f3cd7(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ba17f343c58f3cd7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ba17f343c58f3cd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BA17F343C58F3CD7,
        GROUP_NAME,
        "count_rust_version_s_s_ba17f343c58f3cd7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ba17f343c58f3cd7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ba17f343c58f3cd7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ba17f343c58f3cd7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ba17f343c58f3cd7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ba17f343c58f3cd7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ba17f343c58f3cd7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ba17f343c58f3cd7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ba17f343c58f3cd7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ba17f343c58f3cd7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ba17f343c58f3cd7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ba17f343c58f3cd7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ba17f343c58f3cd7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ba17f343c58f3cd7)]
    fn reference_ba17f343c58f3cd7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ba17f343c58f3cd7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d33c67a61c207883(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D33C67A61C207883,
        GROUP_NAME,
        "count_rust_https_elasticmapreduce_d33c67a61c207883"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d33c67a61c207883)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d33c67a61c207883)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d33c67a61c207883)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d33c67a61c207883)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d33c67a61c207883)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d33c67a61c207883)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d33c67a61c207883)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d33c67a61c207883)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d33c67a61c207883)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d33c67a61c207883)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d33c67a61c207883)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d33c67a61c207883)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d33c67a61c207883)]
    fn rust_d33c67a61c207883(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d33c67a61c207883"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d33c67a61c207883(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D33C67A61C207883,
        GROUP_NAME,
        "count_rust_https_elasticmapreduce_d33c67a61c207883"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d33c67a61c207883)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d33c67a61c207883)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d33c67a61c207883)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d33c67a61c207883)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d33c67a61c207883)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d33c67a61c207883)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d33c67a61c207883)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d33c67a61c207883)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d33c67a61c207883)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d33c67a61c207883)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d33c67a61c207883)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d33c67a61c207883)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d33c67a61c207883)]
    fn reference_d33c67a61c207883(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d33c67a61c207883"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_417a52987ef90021(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_417A52987EF90021,
        GROUP_NAME,
        "count_rust_https_elasticmapreduce_417a52987ef90021"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_417a52987ef90021)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_417a52987ef90021)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_417a52987ef90021)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_417a52987ef90021)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_417a52987ef90021)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_417a52987ef90021)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_417a52987ef90021)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_417a52987ef90021)]
    #[bench::space_run(args = (8usize), setup = setup_rust_417a52987ef90021)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_417a52987ef90021)]
    #[bench::alternating(args = (10usize), setup = setup_rust_417a52987ef90021)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_417a52987ef90021)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_417a52987ef90021)]
    fn rust_417a52987ef90021(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_417a52987ef90021"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_417a52987ef90021(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_417A52987EF90021,
        GROUP_NAME,
        "count_rust_https_elasticmapreduce_417a52987ef90021"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_417a52987ef90021)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_417a52987ef90021)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_417a52987ef90021)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_417a52987ef90021)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_417a52987ef90021)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_417a52987ef90021)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_417a52987ef90021)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_417a52987ef90021)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_417a52987ef90021)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_417a52987ef90021)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_417a52987ef90021)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_417a52987ef90021)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_417a52987ef90021)]
    fn reference_417a52987ef90021(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_417a52987ef90021"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d4032912169232d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D4032912169232D7,
        GROUP_NAME,
        "count_rust_p_prefix_p_hours_d4032912169232d7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d4032912169232d7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d4032912169232d7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d4032912169232d7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d4032912169232d7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d4032912169232d7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d4032912169232d7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d4032912169232d7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d4032912169232d7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d4032912169232d7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d4032912169232d7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d4032912169232d7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d4032912169232d7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d4032912169232d7)]
    fn rust_d4032912169232d7(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d4032912169232d7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d4032912169232d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D4032912169232D7,
        GROUP_NAME,
        "count_rust_p_prefix_p_hours_d4032912169232d7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d4032912169232d7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d4032912169232d7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d4032912169232d7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d4032912169232d7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d4032912169232d7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d4032912169232d7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d4032912169232d7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d4032912169232d7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d4032912169232d7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d4032912169232d7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d4032912169232d7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d4032912169232d7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d4032912169232d7)]
    fn reference_d4032912169232d7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d4032912169232d7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_31e628241e639d04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_31E628241E639D04,
        GROUP_NAME,
        "count_python_s_d_s_31e628241e639d04"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_31e628241e639d04)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_31e628241e639d04)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_31e628241e639d04)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_31e628241e639d04)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_31e628241e639d04)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_31e628241e639d04)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_31e628241e639d04)]
    #[bench::zero_run(args = (7usize), setup = setup_native_31e628241e639d04)]
    #[bench::space_run(args = (8usize), setup = setup_native_31e628241e639d04)]
    #[bench::newline_run(args = (9usize), setup = setup_native_31e628241e639d04)]
    #[bench::alternating(args = (10usize), setup = setup_native_31e628241e639d04)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_31e628241e639d04)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_31e628241e639d04)]
    fn native_31e628241e639d04(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_31e628241e639d04"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_31e628241e639d04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_31E628241E639D04, GROUP_NAME, "count_rust_s_d_s_31e628241e639d04")]
    #[bench::empty(args = (0usize), setup = setup_rust_31e628241e639d04)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_31e628241e639d04)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_31e628241e639d04)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_31e628241e639d04)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_31e628241e639d04)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_31e628241e639d04)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_31e628241e639d04)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_31e628241e639d04)]
    #[bench::space_run(args = (8usize), setup = setup_rust_31e628241e639d04)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_31e628241e639d04)]
    #[bench::alternating(args = (10usize), setup = setup_rust_31e628241e639d04)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_31e628241e639d04)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_31e628241e639d04)]
    fn rust_31e628241e639d04(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_31e628241e639d04"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_31e628241e639d04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_31E628241E639D04,
        GROUP_NAME,
        "count_rust_s_d_s_31e628241e639d04"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_31e628241e639d04)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_31e628241e639d04)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_31e628241e639d04)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_31e628241e639d04)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_31e628241e639d04)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_31e628241e639d04)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_31e628241e639d04)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_31e628241e639d04)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_31e628241e639d04)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_31e628241e639d04)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_31e628241e639d04)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_31e628241e639d04)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_31e628241e639d04)]
    fn reference_31e628241e639d04(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_31e628241e639d04"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3f93300af66c88ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3F93300AF66C88EC,
        GROUP_NAME,
        "count_rust_p_p_eriod_p_3f93300af66c88ec"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3f93300af66c88ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3f93300af66c88ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3f93300af66c88ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3f93300af66c88ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3f93300af66c88ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3f93300af66c88ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3f93300af66c88ec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3f93300af66c88ec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3f93300af66c88ec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3f93300af66c88ec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3f93300af66c88ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3f93300af66c88ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3f93300af66c88ec)]
    fn rust_3f93300af66c88ec(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3f93300af66c88ec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3f93300af66c88ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3F93300AF66C88EC,
        GROUP_NAME,
        "count_rust_p_p_eriod_p_3f93300af66c88ec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3f93300af66c88ec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3f93300af66c88ec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3f93300af66c88ec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3f93300af66c88ec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3f93300af66c88ec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3f93300af66c88ec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3f93300af66c88ec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3f93300af66c88ec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3f93300af66c88ec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3f93300af66c88ec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3f93300af66c88ec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3f93300af66c88ec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3f93300af66c88ec)]
    fn reference_3f93300af66c88ec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3f93300af66c88ec"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8b852a89d7820dab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8B852A89D7820DAB,
        GROUP_NAME,
        "count_python_s_s_s_d_8b852a89d7820dab"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8b852a89d7820dab)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8b852a89d7820dab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8b852a89d7820dab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8b852a89d7820dab)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8b852a89d7820dab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8b852a89d7820dab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8b852a89d7820dab)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8b852a89d7820dab)]
    #[bench::space_run(args = (8usize), setup = setup_native_8b852a89d7820dab)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8b852a89d7820dab)]
    #[bench::alternating(args = (10usize), setup = setup_native_8b852a89d7820dab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8b852a89d7820dab)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8b852a89d7820dab)]
    fn native_8b852a89d7820dab(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8b852a89d7820dab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8b852a89d7820dab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8B852A89D7820DAB,
        GROUP_NAME,
        "count_rust_s_s_s_d_8b852a89d7820dab"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8b852a89d7820dab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8b852a89d7820dab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8b852a89d7820dab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8b852a89d7820dab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8b852a89d7820dab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8b852a89d7820dab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8b852a89d7820dab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8b852a89d7820dab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8b852a89d7820dab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8b852a89d7820dab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8b852a89d7820dab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8b852a89d7820dab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8b852a89d7820dab)]
    fn rust_8b852a89d7820dab(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8b852a89d7820dab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8b852a89d7820dab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8B852A89D7820DAB,
        GROUP_NAME,
        "count_rust_s_s_s_d_8b852a89d7820dab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8b852a89d7820dab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8b852a89d7820dab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8b852a89d7820dab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8b852a89d7820dab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8b852a89d7820dab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8b852a89d7820dab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8b852a89d7820dab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8b852a89d7820dab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8b852a89d7820dab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8b852a89d7820dab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8b852a89d7820dab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8b852a89d7820dab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8b852a89d7820dab)]
    fn reference_8b852a89d7820dab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8b852a89d7820dab"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d9440ecdc9e061f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D9440ECDC9E061F0,
        GROUP_NAME,
        "count_python_pattern_d9440ecdc9e061f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d9440ecdc9e061f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d9440ecdc9e061f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d9440ecdc9e061f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d9440ecdc9e061f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d9440ecdc9e061f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d9440ecdc9e061f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d9440ecdc9e061f0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d9440ecdc9e061f0)]
    #[bench::space_run(args = (8usize), setup = setup_native_d9440ecdc9e061f0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d9440ecdc9e061f0)]
    #[bench::alternating(args = (10usize), setup = setup_native_d9440ecdc9e061f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d9440ecdc9e061f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d9440ecdc9e061f0)]
    fn native_d9440ecdc9e061f0(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d9440ecdc9e061f0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d9440ecdc9e061f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D9440ECDC9E061F0,
        GROUP_NAME,
        "count_rust_pattern_d9440ecdc9e061f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d9440ecdc9e061f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d9440ecdc9e061f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d9440ecdc9e061f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d9440ecdc9e061f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d9440ecdc9e061f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d9440ecdc9e061f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d9440ecdc9e061f0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d9440ecdc9e061f0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d9440ecdc9e061f0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d9440ecdc9e061f0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d9440ecdc9e061f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d9440ecdc9e061f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d9440ecdc9e061f0)]
    fn rust_d9440ecdc9e061f0(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d9440ecdc9e061f0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d9440ecdc9e061f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D9440ECDC9E061F0,
        GROUP_NAME,
        "count_rust_pattern_d9440ecdc9e061f0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d9440ecdc9e061f0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d9440ecdc9e061f0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d9440ecdc9e061f0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d9440ecdc9e061f0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d9440ecdc9e061f0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d9440ecdc9e061f0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d9440ecdc9e061f0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d9440ecdc9e061f0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d9440ecdc9e061f0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d9440ecdc9e061f0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d9440ecdc9e061f0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d9440ecdc9e061f0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d9440ecdc9e061f0)]
    fn reference_d9440ecdc9e061f0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d9440ecdc9e061f0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6d3a5c2f3aaf9188(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6D3A5C2F3AAF9188,
        GROUP_NAME,
        "count_python_s_s_s_6d3a5c2f3aaf9188"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6d3a5c2f3aaf9188)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6d3a5c2f3aaf9188)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6d3a5c2f3aaf9188)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6d3a5c2f3aaf9188)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6d3a5c2f3aaf9188)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6d3a5c2f3aaf9188)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6d3a5c2f3aaf9188)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6d3a5c2f3aaf9188)]
    #[bench::space_run(args = (8usize), setup = setup_native_6d3a5c2f3aaf9188)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6d3a5c2f3aaf9188)]
    #[bench::alternating(args = (10usize), setup = setup_native_6d3a5c2f3aaf9188)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6d3a5c2f3aaf9188)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6d3a5c2f3aaf9188)]
    fn native_6d3a5c2f3aaf9188(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6d3a5c2f3aaf9188"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6d3a5c2f3aaf9188(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6D3A5C2F3AAF9188, GROUP_NAME, "count_rust_s_s_s_6d3a5c2f3aaf9188")]
    #[bench::empty(args = (0usize), setup = setup_rust_6d3a5c2f3aaf9188)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6d3a5c2f3aaf9188)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6d3a5c2f3aaf9188)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6d3a5c2f3aaf9188)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6d3a5c2f3aaf9188)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6d3a5c2f3aaf9188)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6d3a5c2f3aaf9188)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6d3a5c2f3aaf9188)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6d3a5c2f3aaf9188)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6d3a5c2f3aaf9188)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6d3a5c2f3aaf9188)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6d3a5c2f3aaf9188)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6d3a5c2f3aaf9188)]
    fn rust_6d3a5c2f3aaf9188(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6d3a5c2f3aaf9188"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6d3a5c2f3aaf9188(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6D3A5C2F3AAF9188,
        GROUP_NAME,
        "count_rust_s_s_s_6d3a5c2f3aaf9188"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6d3a5c2f3aaf9188)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6d3a5c2f3aaf9188)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6d3a5c2f3aaf9188)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6d3a5c2f3aaf9188)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6d3a5c2f3aaf9188)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6d3a5c2f3aaf9188)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6d3a5c2f3aaf9188)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6d3a5c2f3aaf9188)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6d3a5c2f3aaf9188)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6d3a5c2f3aaf9188)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6d3a5c2f3aaf9188)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6d3a5c2f3aaf9188)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6d3a5c2f3aaf9188)]
    fn reference_6d3a5c2f3aaf9188(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6d3a5c2f3aaf9188"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c328a9f4e0e39848(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_C328A9F4E0E39848, GROUP_NAME, "count_python_d_c328a9f4e0e39848")]
    #[bench::empty(args = (0usize), setup = setup_native_c328a9f4e0e39848)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c328a9f4e0e39848)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c328a9f4e0e39848)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c328a9f4e0e39848)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c328a9f4e0e39848)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c328a9f4e0e39848)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c328a9f4e0e39848)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c328a9f4e0e39848)]
    #[bench::space_run(args = (8usize), setup = setup_native_c328a9f4e0e39848)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c328a9f4e0e39848)]
    #[bench::alternating(args = (10usize), setup = setup_native_c328a9f4e0e39848)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c328a9f4e0e39848)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c328a9f4e0e39848)]
    fn native_c328a9f4e0e39848(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c328a9f4e0e39848"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c328a9f4e0e39848(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C328A9F4E0E39848, GROUP_NAME, "count_rust_d_c328a9f4e0e39848")]
    #[bench::empty(args = (0usize), setup = setup_rust_c328a9f4e0e39848)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c328a9f4e0e39848)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c328a9f4e0e39848)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c328a9f4e0e39848)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c328a9f4e0e39848)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c328a9f4e0e39848)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c328a9f4e0e39848)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c328a9f4e0e39848)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c328a9f4e0e39848)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c328a9f4e0e39848)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c328a9f4e0e39848)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c328a9f4e0e39848)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c328a9f4e0e39848)]
    fn rust_c328a9f4e0e39848(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c328a9f4e0e39848"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c328a9f4e0e39848(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C328A9F4E0E39848,
        GROUP_NAME,
        "count_rust_d_c328a9f4e0e39848"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c328a9f4e0e39848)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c328a9f4e0e39848)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c328a9f4e0e39848)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c328a9f4e0e39848)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c328a9f4e0e39848)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c328a9f4e0e39848)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c328a9f4e0e39848)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c328a9f4e0e39848)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c328a9f4e0e39848)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c328a9f4e0e39848)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c328a9f4e0e39848)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c328a9f4e0e39848)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c328a9f4e0e39848)]
    fn reference_c328a9f4e0e39848(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c328a9f4e0e39848"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ec9b9bfad036793e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EC9B9BFAD036793E,
        GROUP_NAME,
        "count_python_w_s_ec9b9bfad036793e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ec9b9bfad036793e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ec9b9bfad036793e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ec9b9bfad036793e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ec9b9bfad036793e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ec9b9bfad036793e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ec9b9bfad036793e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ec9b9bfad036793e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ec9b9bfad036793e)]
    #[bench::space_run(args = (8usize), setup = setup_native_ec9b9bfad036793e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ec9b9bfad036793e)]
    #[bench::alternating(args = (10usize), setup = setup_native_ec9b9bfad036793e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ec9b9bfad036793e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ec9b9bfad036793e)]
    fn native_ec9b9bfad036793e(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ec9b9bfad036793e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec9b9bfad036793e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EC9B9BFAD036793E, GROUP_NAME, "count_rust_w_s_ec9b9bfad036793e")]
    #[bench::empty(args = (0usize), setup = setup_rust_ec9b9bfad036793e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec9b9bfad036793e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec9b9bfad036793e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec9b9bfad036793e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec9b9bfad036793e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec9b9bfad036793e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec9b9bfad036793e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec9b9bfad036793e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec9b9bfad036793e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec9b9bfad036793e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec9b9bfad036793e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec9b9bfad036793e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec9b9bfad036793e)]
    fn rust_ec9b9bfad036793e(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec9b9bfad036793e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec9b9bfad036793e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC9B9BFAD036793E,
        GROUP_NAME,
        "count_rust_w_s_ec9b9bfad036793e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec9b9bfad036793e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec9b9bfad036793e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec9b9bfad036793e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec9b9bfad036793e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec9b9bfad036793e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec9b9bfad036793e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec9b9bfad036793e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec9b9bfad036793e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec9b9bfad036793e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec9b9bfad036793e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec9b9bfad036793e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec9b9bfad036793e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec9b9bfad036793e)]
    fn reference_ec9b9bfad036793e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec9b9bfad036793e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_62e3f6f5a732a239(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_62E3F6F5A732A239,
        GROUP_NAME,
        "count_python_s_s_w_s_62e3f6f5a732a239"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_62e3f6f5a732a239)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_62e3f6f5a732a239)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_62e3f6f5a732a239)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_62e3f6f5a732a239)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_62e3f6f5a732a239)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_62e3f6f5a732a239)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_62e3f6f5a732a239)]
    #[bench::zero_run(args = (7usize), setup = setup_native_62e3f6f5a732a239)]
    #[bench::space_run(args = (8usize), setup = setup_native_62e3f6f5a732a239)]
    #[bench::newline_run(args = (9usize), setup = setup_native_62e3f6f5a732a239)]
    #[bench::alternating(args = (10usize), setup = setup_native_62e3f6f5a732a239)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_62e3f6f5a732a239)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_62e3f6f5a732a239)]
    fn native_62e3f6f5a732a239(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_62e3f6f5a732a239"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_62e3f6f5a732a239(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_62E3F6F5A732A239,
        GROUP_NAME,
        "count_rust_s_s_w_s_62e3f6f5a732a239"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_62e3f6f5a732a239)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_62e3f6f5a732a239)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_62e3f6f5a732a239)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_62e3f6f5a732a239)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_62e3f6f5a732a239)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_62e3f6f5a732a239)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_62e3f6f5a732a239)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_62e3f6f5a732a239)]
    #[bench::space_run(args = (8usize), setup = setup_rust_62e3f6f5a732a239)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_62e3f6f5a732a239)]
    #[bench::alternating(args = (10usize), setup = setup_rust_62e3f6f5a732a239)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_62e3f6f5a732a239)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_62e3f6f5a732a239)]
    fn rust_62e3f6f5a732a239(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_62e3f6f5a732a239"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_62e3f6f5a732a239(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_62E3F6F5A732A239,
        GROUP_NAME,
        "count_rust_s_s_w_s_62e3f6f5a732a239"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_62e3f6f5a732a239)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_62e3f6f5a732a239)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_62e3f6f5a732a239)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_62e3f6f5a732a239)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_62e3f6f5a732a239)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_62e3f6f5a732a239)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_62e3f6f5a732a239)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_62e3f6f5a732a239)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_62e3f6f5a732a239)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_62e3f6f5a732a239)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_62e3f6f5a732a239)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_62e3f6f5a732a239)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_62e3f6f5a732a239)]
    fn reference_62e3f6f5a732a239(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_62e3f6f5a732a239"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e4ccfbb9df4d6973(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E4CCFBB9DF4D6973,
        GROUP_NAME,
        "count_python_w_s_s_w_e4ccfbb9df4d6973"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e4ccfbb9df4d6973)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e4ccfbb9df4d6973)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e4ccfbb9df4d6973)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e4ccfbb9df4d6973)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e4ccfbb9df4d6973)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e4ccfbb9df4d6973)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e4ccfbb9df4d6973)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e4ccfbb9df4d6973)]
    #[bench::space_run(args = (8usize), setup = setup_native_e4ccfbb9df4d6973)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e4ccfbb9df4d6973)]
    #[bench::alternating(args = (10usize), setup = setup_native_e4ccfbb9df4d6973)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e4ccfbb9df4d6973)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e4ccfbb9df4d6973)]
    fn native_e4ccfbb9df4d6973(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e4ccfbb9df4d6973"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e4ccfbb9df4d6973(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E4CCFBB9DF4D6973,
        GROUP_NAME,
        "count_rust_w_s_s_w_e4ccfbb9df4d6973"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e4ccfbb9df4d6973)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e4ccfbb9df4d6973)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e4ccfbb9df4d6973)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e4ccfbb9df4d6973)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e4ccfbb9df4d6973)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e4ccfbb9df4d6973)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e4ccfbb9df4d6973)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e4ccfbb9df4d6973)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e4ccfbb9df4d6973)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e4ccfbb9df4d6973)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e4ccfbb9df4d6973)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e4ccfbb9df4d6973)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e4ccfbb9df4d6973)]
    fn rust_e4ccfbb9df4d6973(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e4ccfbb9df4d6973"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e4ccfbb9df4d6973(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E4CCFBB9DF4D6973,
        GROUP_NAME,
        "count_rust_w_s_s_w_e4ccfbb9df4d6973"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e4ccfbb9df4d6973)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e4ccfbb9df4d6973)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e4ccfbb9df4d6973)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e4ccfbb9df4d6973)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e4ccfbb9df4d6973)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e4ccfbb9df4d6973)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e4ccfbb9df4d6973)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e4ccfbb9df4d6973)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e4ccfbb9df4d6973)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e4ccfbb9df4d6973)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e4ccfbb9df4d6973)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e4ccfbb9df4d6973)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e4ccfbb9df4d6973)]
    fn reference_e4ccfbb9df4d6973(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e4ccfbb9df4d6973"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3c378e6163b4849b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3C378E6163B4849B,
        GROUP_NAME,
        "count_python_s_s_3c378e6163b4849b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3c378e6163b4849b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3c378e6163b4849b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3c378e6163b4849b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3c378e6163b4849b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3c378e6163b4849b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3c378e6163b4849b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3c378e6163b4849b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3c378e6163b4849b)]
    #[bench::space_run(args = (8usize), setup = setup_native_3c378e6163b4849b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3c378e6163b4849b)]
    #[bench::alternating(args = (10usize), setup = setup_native_3c378e6163b4849b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3c378e6163b4849b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3c378e6163b4849b)]
    fn native_3c378e6163b4849b(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3c378e6163b4849b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3c378e6163b4849b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3C378E6163B4849B, GROUP_NAME, "count_rust_s_s_3c378e6163b4849b")]
    #[bench::empty(args = (0usize), setup = setup_rust_3c378e6163b4849b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3c378e6163b4849b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3c378e6163b4849b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3c378e6163b4849b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3c378e6163b4849b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3c378e6163b4849b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3c378e6163b4849b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3c378e6163b4849b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3c378e6163b4849b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3c378e6163b4849b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3c378e6163b4849b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3c378e6163b4849b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3c378e6163b4849b)]
    fn rust_3c378e6163b4849b(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3c378e6163b4849b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3c378e6163b4849b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3C378E6163B4849B,
        GROUP_NAME,
        "count_rust_s_s_3c378e6163b4849b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3c378e6163b4849b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3c378e6163b4849b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3c378e6163b4849b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3c378e6163b4849b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3c378e6163b4849b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3c378e6163b4849b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3c378e6163b4849b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3c378e6163b4849b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3c378e6163b4849b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3c378e6163b4849b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3c378e6163b4849b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3c378e6163b4849b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3c378e6163b4849b)]
    fn reference_3c378e6163b4849b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3c378e6163b4849b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_68b07abdcf982bab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_68B07ABDCF982BAB,
        GROUP_NAME,
        "count_python_w_s_68b07abdcf982bab"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_68b07abdcf982bab)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_68b07abdcf982bab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_68b07abdcf982bab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_68b07abdcf982bab)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_68b07abdcf982bab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_68b07abdcf982bab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_68b07abdcf982bab)]
    #[bench::zero_run(args = (7usize), setup = setup_native_68b07abdcf982bab)]
    #[bench::space_run(args = (8usize), setup = setup_native_68b07abdcf982bab)]
    #[bench::newline_run(args = (9usize), setup = setup_native_68b07abdcf982bab)]
    #[bench::alternating(args = (10usize), setup = setup_native_68b07abdcf982bab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_68b07abdcf982bab)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_68b07abdcf982bab)]
    fn native_68b07abdcf982bab(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_68b07abdcf982bab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_68b07abdcf982bab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_68B07ABDCF982BAB, GROUP_NAME, "count_rust_w_s_68b07abdcf982bab")]
    #[bench::empty(args = (0usize), setup = setup_rust_68b07abdcf982bab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_68b07abdcf982bab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_68b07abdcf982bab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_68b07abdcf982bab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_68b07abdcf982bab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_68b07abdcf982bab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_68b07abdcf982bab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_68b07abdcf982bab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_68b07abdcf982bab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_68b07abdcf982bab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_68b07abdcf982bab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_68b07abdcf982bab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_68b07abdcf982bab)]
    fn rust_68b07abdcf982bab(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_68b07abdcf982bab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_68b07abdcf982bab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_68B07ABDCF982BAB,
        GROUP_NAME,
        "count_rust_w_s_68b07abdcf982bab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_68b07abdcf982bab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_68b07abdcf982bab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_68b07abdcf982bab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_68b07abdcf982bab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_68b07abdcf982bab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_68b07abdcf982bab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_68b07abdcf982bab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_68b07abdcf982bab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_68b07abdcf982bab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_68b07abdcf982bab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_68b07abdcf982bab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_68b07abdcf982bab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_68b07abdcf982bab)]
    fn reference_68b07abdcf982bab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_68b07abdcf982bab"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9ad202e4e0342386(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9AD202E4E0342386,
        GROUP_NAME,
        "count_python_p_name_p_mtls_9ad202e4e0342386"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9ad202e4e0342386)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9ad202e4e0342386)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9ad202e4e0342386)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9ad202e4e0342386)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9ad202e4e0342386)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9ad202e4e0342386)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9ad202e4e0342386)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9ad202e4e0342386)]
    #[bench::space_run(args = (8usize), setup = setup_native_9ad202e4e0342386)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9ad202e4e0342386)]
    #[bench::alternating(args = (10usize), setup = setup_native_9ad202e4e0342386)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9ad202e4e0342386)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9ad202e4e0342386)]
    fn native_9ad202e4e0342386(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9ad202e4e0342386"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9ad202e4e0342386(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9AD202E4E0342386,
        GROUP_NAME,
        "count_rust_p_name_p_mtls_9ad202e4e0342386"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9ad202e4e0342386)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9ad202e4e0342386)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9ad202e4e0342386)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9ad202e4e0342386)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9ad202e4e0342386)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9ad202e4e0342386)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9ad202e4e0342386)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9ad202e4e0342386)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9ad202e4e0342386)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9ad202e4e0342386)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9ad202e4e0342386)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9ad202e4e0342386)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9ad202e4e0342386)]
    fn rust_9ad202e4e0342386(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9ad202e4e0342386"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9ad202e4e0342386(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9AD202E4E0342386,
        GROUP_NAME,
        "count_rust_p_name_p_mtls_9ad202e4e0342386"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9ad202e4e0342386)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9ad202e4e0342386)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9ad202e4e0342386)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9ad202e4e0342386)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9ad202e4e0342386)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9ad202e4e0342386)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9ad202e4e0342386)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9ad202e4e0342386)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9ad202e4e0342386)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9ad202e4e0342386)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9ad202e4e0342386)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9ad202e4e0342386)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9ad202e4e0342386)]
    fn reference_9ad202e4e0342386(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9ad202e4e0342386"
        );
        std::hint::black_box(result)
    }
    fn setup_native_731464a19e23d1d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_731464A19E23D1D5, GROUP_NAME, "count_python_s_731464a19e23d1d5")]
    #[bench::empty(args = (0usize), setup = setup_native_731464a19e23d1d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_731464a19e23d1d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_731464a19e23d1d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_731464a19e23d1d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_731464a19e23d1d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_731464a19e23d1d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_731464a19e23d1d5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_731464a19e23d1d5)]
    #[bench::space_run(args = (8usize), setup = setup_native_731464a19e23d1d5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_731464a19e23d1d5)]
    #[bench::alternating(args = (10usize), setup = setup_native_731464a19e23d1d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_731464a19e23d1d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_731464a19e23d1d5)]
    fn native_731464a19e23d1d5(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_731464a19e23d1d5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_731464a19e23d1d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_731464A19E23D1D5, GROUP_NAME, "count_rust_s_731464a19e23d1d5")]
    #[bench::empty(args = (0usize), setup = setup_rust_731464a19e23d1d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_731464a19e23d1d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_731464a19e23d1d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_731464a19e23d1d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_731464a19e23d1d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_731464a19e23d1d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_731464a19e23d1d5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_731464a19e23d1d5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_731464a19e23d1d5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_731464a19e23d1d5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_731464a19e23d1d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_731464a19e23d1d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_731464a19e23d1d5)]
    fn rust_731464a19e23d1d5(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_731464a19e23d1d5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_731464a19e23d1d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_731464A19E23D1D5,
        GROUP_NAME,
        "count_rust_s_731464a19e23d1d5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_731464a19e23d1d5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_731464a19e23d1d5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_731464a19e23d1d5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_731464a19e23d1d5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_731464a19e23d1d5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_731464a19e23d1d5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_731464a19e23d1d5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_731464a19e23d1d5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_731464a19e23d1d5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_731464a19e23d1d5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_731464a19e23d1d5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_731464a19e23d1d5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_731464a19e23d1d5)]
    fn reference_731464a19e23d1d5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_731464a19e23d1d5"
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
                criterion::BenchmarkId::new(NATIVE_9A93E4E406F2217A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9a93e4e406f2217a(regime);
                    bencher.iter(|| native_9a93e4e406f2217a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9A93E4E406F2217A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9a93e4e406f2217a(regime);
                    bencher.iter(|| rust_9a93e4e406f2217a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9A93E4E406F2217A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9a93e4e406f2217a(regime);
                    bencher.iter(|| reference_9a93e4e406f2217a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D6A809BD07E95347.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d6a809bd07e95347(regime);
                    bencher.iter(|| native_d6a809bd07e95347(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D6A809BD07E95347.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d6a809bd07e95347(regime);
                    bencher.iter(|| rust_d6a809bd07e95347(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D6A809BD07E95347.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d6a809bd07e95347(regime);
                    bencher.iter(|| reference_d6a809bd07e95347(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AB34942507278BA9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ab34942507278ba9(regime);
                    bencher.iter(|| rust_ab34942507278ba9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AB34942507278BA9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ab34942507278ba9(regime);
                    bencher.iter(|| reference_ab34942507278ba9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC748D04E90AFACF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc748d04e90afacf(regime);
                    bencher.iter(|| rust_cc748d04e90afacf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC748D04E90AFACF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc748d04e90afacf(regime);
                    bencher.iter(|| reference_cc748d04e90afacf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B1B021E478460FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b1b021e478460ff(regime);
                    bencher.iter(|| rust_1b1b021e478460ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B1B021E478460FF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b1b021e478460ff(regime);
                    bencher.iter(|| reference_1b1b021e478460ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2DF485053B586D92.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2df485053b586d92(regime);
                    bencher.iter(|| native_2df485053b586d92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2DF485053B586D92.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2df485053b586d92(regime);
                    bencher.iter(|| rust_2df485053b586d92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2DF485053B586D92.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2df485053b586d92(regime);
                    bencher.iter(|| reference_2df485053b586d92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7642D0BCFA7A80CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7642d0bcfa7a80ca(regime);
                    bencher.iter(|| native_7642d0bcfa7a80ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7642D0BCFA7A80CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7642d0bcfa7a80ca(regime);
                    bencher.iter(|| rust_7642d0bcfa7a80ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7642D0BCFA7A80CA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7642d0bcfa7a80ca(regime);
                    bencher.iter(|| reference_7642d0bcfa7a80ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4A1366B5E926AB5A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4a1366b5e926ab5a(regime);
                    bencher.iter(|| native_4a1366b5e926ab5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4A1366B5E926AB5A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4a1366b5e926ab5a(regime);
                    bencher.iter(|| rust_4a1366b5e926ab5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4A1366B5E926AB5A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4a1366b5e926ab5a(regime);
                    bencher.iter(|| reference_4a1366b5e926ab5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D820022FFB8DAD45.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d820022ffb8dad45(regime);
                    bencher.iter(|| native_d820022ffb8dad45(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D820022FFB8DAD45.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d820022ffb8dad45(regime);
                    bencher.iter(|| rust_d820022ffb8dad45(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D820022FFB8DAD45.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d820022ffb8dad45(regime);
                    bencher.iter(|| reference_d820022ffb8dad45(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ECCB3D6E840D3CF9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eccb3d6e840d3cf9(regime);
                    bencher.iter(|| native_eccb3d6e840d3cf9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ECCB3D6E840D3CF9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eccb3d6e840d3cf9(regime);
                    bencher.iter(|| rust_eccb3d6e840d3cf9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ECCB3D6E840D3CF9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eccb3d6e840d3cf9(regime);
                    bencher.iter(|| reference_eccb3d6e840d3cf9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_323282517CCA10EF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_323282517cca10ef(regime);
                    bencher.iter(|| native_323282517cca10ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_323282517CCA10EF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_323282517cca10ef(regime);
                    bencher.iter(|| rust_323282517cca10ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_323282517CCA10EF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_323282517cca10ef(regime);
                    bencher.iter(|| reference_323282517cca10ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3BD9C538B5CC861C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3bd9c538b5cc861c(regime);
                    bencher.iter(|| native_3bd9c538b5cc861c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3BD9C538B5CC861C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3bd9c538b5cc861c(regime);
                    bencher.iter(|| rust_3bd9c538b5cc861c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3BD9C538B5CC861C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3bd9c538b5cc861c(regime);
                    bencher.iter(|| reference_3bd9c538b5cc861c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4A7EEA18B08D0597.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4a7eea18b08d0597(regime);
                    bencher.iter(|| native_4a7eea18b08d0597(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4A7EEA18B08D0597.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4a7eea18b08d0597(regime);
                    bencher.iter(|| rust_4a7eea18b08d0597(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4A7EEA18B08D0597.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4a7eea18b08d0597(regime);
                    bencher.iter(|| reference_4a7eea18b08d0597(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3DEEC61FC73AE76A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3deec61fc73ae76a(regime);
                    bencher.iter(|| native_3deec61fc73ae76a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3DEEC61FC73AE76A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3deec61fc73ae76a(regime);
                    bencher.iter(|| rust_3deec61fc73ae76a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3DEEC61FC73AE76A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3deec61fc73ae76a(regime);
                    bencher.iter(|| reference_3deec61fc73ae76a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_276C7B4F79549139.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_276c7b4f79549139(regime);
                    bencher.iter(|| rust_276c7b4f79549139(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_276C7B4F79549139.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_276c7b4f79549139(regime);
                    bencher.iter(|| reference_276c7b4f79549139(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BA17F343C58F3CD7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ba17f343c58f3cd7(regime);
                    bencher.iter(|| native_ba17f343c58f3cd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BA17F343C58F3CD7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ba17f343c58f3cd7(regime);
                    bencher.iter(|| rust_ba17f343c58f3cd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BA17F343C58F3CD7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ba17f343c58f3cd7(regime);
                    bencher.iter(|| reference_ba17f343c58f3cd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D33C67A61C207883.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d33c67a61c207883(regime);
                    bencher.iter(|| rust_d33c67a61c207883(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D33C67A61C207883.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d33c67a61c207883(regime);
                    bencher.iter(|| reference_d33c67a61c207883(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_417A52987EF90021.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_417a52987ef90021(regime);
                    bencher.iter(|| rust_417a52987ef90021(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_417A52987EF90021.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_417a52987ef90021(regime);
                    bencher.iter(|| reference_417a52987ef90021(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D4032912169232D7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d4032912169232d7(regime);
                    bencher.iter(|| rust_d4032912169232d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D4032912169232D7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d4032912169232d7(regime);
                    bencher.iter(|| reference_d4032912169232d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_31E628241E639D04.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_31e628241e639d04(regime);
                    bencher.iter(|| native_31e628241e639d04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_31E628241E639D04.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_31e628241e639d04(regime);
                    bencher.iter(|| rust_31e628241e639d04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_31E628241E639D04.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_31e628241e639d04(regime);
                    bencher.iter(|| reference_31e628241e639d04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3F93300AF66C88EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3f93300af66c88ec(regime);
                    bencher.iter(|| rust_3f93300af66c88ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3F93300AF66C88EC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3f93300af66c88ec(regime);
                    bencher.iter(|| reference_3f93300af66c88ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8B852A89D7820DAB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8b852a89d7820dab(regime);
                    bencher.iter(|| native_8b852a89d7820dab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8B852A89D7820DAB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8b852a89d7820dab(regime);
                    bencher.iter(|| rust_8b852a89d7820dab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8B852A89D7820DAB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8b852a89d7820dab(regime);
                    bencher.iter(|| reference_8b852a89d7820dab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D9440ECDC9E061F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d9440ecdc9e061f0(regime);
                    bencher.iter(|| native_d9440ecdc9e061f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D9440ECDC9E061F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d9440ecdc9e061f0(regime);
                    bencher.iter(|| rust_d9440ecdc9e061f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D9440ECDC9E061F0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d9440ecdc9e061f0(regime);
                    bencher.iter(|| reference_d9440ecdc9e061f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6D3A5C2F3AAF9188.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6d3a5c2f3aaf9188(regime);
                    bencher.iter(|| native_6d3a5c2f3aaf9188(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6D3A5C2F3AAF9188.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6d3a5c2f3aaf9188(regime);
                    bencher.iter(|| rust_6d3a5c2f3aaf9188(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6D3A5C2F3AAF9188.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6d3a5c2f3aaf9188(regime);
                    bencher.iter(|| reference_6d3a5c2f3aaf9188(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C328A9F4E0E39848.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c328a9f4e0e39848(regime);
                    bencher.iter(|| native_c328a9f4e0e39848(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C328A9F4E0E39848.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c328a9f4e0e39848(regime);
                    bencher.iter(|| rust_c328a9f4e0e39848(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C328A9F4E0E39848.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c328a9f4e0e39848(regime);
                    bencher.iter(|| reference_c328a9f4e0e39848(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EC9B9BFAD036793E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ec9b9bfad036793e(regime);
                    bencher.iter(|| native_ec9b9bfad036793e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC9B9BFAD036793E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec9b9bfad036793e(regime);
                    bencher.iter(|| rust_ec9b9bfad036793e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC9B9BFAD036793E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec9b9bfad036793e(regime);
                    bencher.iter(|| reference_ec9b9bfad036793e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_62E3F6F5A732A239.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_62e3f6f5a732a239(regime);
                    bencher.iter(|| native_62e3f6f5a732a239(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_62E3F6F5A732A239.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_62e3f6f5a732a239(regime);
                    bencher.iter(|| rust_62e3f6f5a732a239(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_62E3F6F5A732A239.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_62e3f6f5a732a239(regime);
                    bencher.iter(|| reference_62e3f6f5a732a239(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E4CCFBB9DF4D6973.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e4ccfbb9df4d6973(regime);
                    bencher.iter(|| native_e4ccfbb9df4d6973(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E4CCFBB9DF4D6973.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e4ccfbb9df4d6973(regime);
                    bencher.iter(|| rust_e4ccfbb9df4d6973(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E4CCFBB9DF4D6973.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e4ccfbb9df4d6973(regime);
                    bencher.iter(|| reference_e4ccfbb9df4d6973(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3C378E6163B4849B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3c378e6163b4849b(regime);
                    bencher.iter(|| native_3c378e6163b4849b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3C378E6163B4849B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3c378e6163b4849b(regime);
                    bencher.iter(|| rust_3c378e6163b4849b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3C378E6163B4849B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3c378e6163b4849b(regime);
                    bencher.iter(|| reference_3c378e6163b4849b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_68B07ABDCF982BAB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_68b07abdcf982bab(regime);
                    bencher.iter(|| native_68b07abdcf982bab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_68B07ABDCF982BAB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_68b07abdcf982bab(regime);
                    bencher.iter(|| rust_68b07abdcf982bab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_68B07ABDCF982BAB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_68b07abdcf982bab(regime);
                    bencher.iter(|| reference_68b07abdcf982bab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9AD202E4E0342386.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9ad202e4e0342386(regime);
                    bencher.iter(|| native_9ad202e4e0342386(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9AD202E4E0342386.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9ad202e4e0342386(regime);
                    bencher.iter(|| rust_9ad202e4e0342386(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9AD202E4E0342386.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9ad202e4e0342386(regime);
                    bencher.iter(|| reference_9ad202e4e0342386(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_731464A19E23D1D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_731464a19e23d1d5(regime);
                    bencher.iter(|| native_731464a19e23d1d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_731464A19E23D1D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_731464a19e23d1d5(regime);
                    bencher.iter(|| rust_731464a19e23d1d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_731464A19E23D1D5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_731464a19e23d1d5(regime);
                    bencher.iter(|| reference_731464a19e23d1d5(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_9A93E4E406F2217A , RUST_9A93E4E406F2217A , REFERENCE_9A93E4E406F2217A , NATIVE_D6A809BD07E95347 , RUST_D6A809BD07E95347 , REFERENCE_D6A809BD07E95347 , RUST_AB34942507278BA9 , REFERENCE_AB34942507278BA9 , RUST_CC748D04E90AFACF , REFERENCE_CC748D04E90AFACF , RUST_1B1B021E478460FF , REFERENCE_1B1B021E478460FF , NATIVE_2DF485053B586D92 , RUST_2DF485053B586D92 , REFERENCE_2DF485053B586D92 , NATIVE_7642D0BCFA7A80CA , RUST_7642D0BCFA7A80CA , REFERENCE_7642D0BCFA7A80CA , NATIVE_4A1366B5E926AB5A , RUST_4A1366B5E926AB5A , REFERENCE_4A1366B5E926AB5A , NATIVE_D820022FFB8DAD45 , RUST_D820022FFB8DAD45 , REFERENCE_D820022FFB8DAD45 , NATIVE_ECCB3D6E840D3CF9 , RUST_ECCB3D6E840D3CF9 , REFERENCE_ECCB3D6E840D3CF9 , NATIVE_323282517CCA10EF , RUST_323282517CCA10EF , REFERENCE_323282517CCA10EF , NATIVE_3BD9C538B5CC861C , RUST_3BD9C538B5CC861C , REFERENCE_3BD9C538B5CC861C , NATIVE_4A7EEA18B08D0597 , RUST_4A7EEA18B08D0597 , REFERENCE_4A7EEA18B08D0597 , NATIVE_3DEEC61FC73AE76A , RUST_3DEEC61FC73AE76A , REFERENCE_3DEEC61FC73AE76A , RUST_276C7B4F79549139 , REFERENCE_276C7B4F79549139 , NATIVE_BA17F343C58F3CD7 , RUST_BA17F343C58F3CD7 , REFERENCE_BA17F343C58F3CD7 , RUST_D33C67A61C207883 , REFERENCE_D33C67A61C207883 , RUST_417A52987EF90021 , REFERENCE_417A52987EF90021 , RUST_D4032912169232D7 , REFERENCE_D4032912169232D7 , NATIVE_31E628241E639D04 , RUST_31E628241E639D04 , REFERENCE_31E628241E639D04 , RUST_3F93300AF66C88EC , REFERENCE_3F93300AF66C88EC , NATIVE_8B852A89D7820DAB , RUST_8B852A89D7820DAB , REFERENCE_8B852A89D7820DAB , NATIVE_D9440ECDC9E061F0 , RUST_D9440ECDC9E061F0 , REFERENCE_D9440ECDC9E061F0 , NATIVE_6D3A5C2F3AAF9188 , RUST_6D3A5C2F3AAF9188 , REFERENCE_6D3A5C2F3AAF9188 , NATIVE_C328A9F4E0E39848 , RUST_C328A9F4E0E39848 , REFERENCE_C328A9F4E0E39848 , NATIVE_EC9B9BFAD036793E , RUST_EC9B9BFAD036793E , REFERENCE_EC9B9BFAD036793E , NATIVE_62E3F6F5A732A239 , RUST_62E3F6F5A732A239 , REFERENCE_62E3F6F5A732A239 , NATIVE_E4CCFBB9DF4D6973 , RUST_E4CCFBB9DF4D6973 , REFERENCE_E4CCFBB9DF4D6973 , NATIVE_3C378E6163B4849B , RUST_3C378E6163B4849B , REFERENCE_3C378E6163B4849B , NATIVE_68B07ABDCF982BAB , RUST_68B07ABDCF982BAB , REFERENCE_68B07ABDCF982BAB , NATIVE_9AD202E4E0342386 , RUST_9AD202E4E0342386 , REFERENCE_9AD202E4E0342386 , NATIVE_731464A19E23D1D5 , RUST_731464A19E23D1D5 , REFERENCE_731464A19E23D1D5] , } , } ,);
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
