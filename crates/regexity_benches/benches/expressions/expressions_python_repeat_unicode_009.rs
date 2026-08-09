//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_repeat_unicode_009";
regexity::regex!(Native0, "\\.[^A-Za-z0-9]+", dialect = Python);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\.[^A-Za-z0-9]+", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "MEDIA:\\S+", dialect = Python);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "MEDIA:\\S+", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "-[^A-Za-z0-9]+", dialect = Python);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "-[^A-Za-z0-9]+", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "-arch\\s+\\w+\\s", dialect = Python);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "-arch\\s+\\w+\\s", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "<a\\s+[^>]*>.*?</a>", dialect = Python);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "<a\\s+[^>]*>.*?</a>", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\[\\d+ depth=(-?\\d+)\\]", dialect = Python);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\[\\d+ depth=(-?\\d+)\\]", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "<a[^>]+href=\"(/watch\\?v=[^\"]+)",
    dialect = Python
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "<a[^>]+href=\"(/watch\\?v=[^\"]+)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "bytes [^/]+/([0-9]+)", dialect = Python);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "bytes [^/]+/([0-9]+)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "checkpoint_\\d+_(\\d+)\\.pt", dialect = Python);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "checkpoint_\\d+_(\\d+)\\.pt", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "<a\\s+href=\"(?P<url>[^\"]+)\"\\s+data-duration=\"\\d+\"\\s+title=\"Download audio directly\">",
    dialect = Python
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "<a\\s+href=\"(?P<url>[^\"]+)\"\\s+data-duration=\"\\d+\"\\s+title=\"Download audio directly\">",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "<img[^>]+src=\\\"(?P<filename>[^\">]*)\\\"[^>]*>",
    dialect = Python
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "<img[^>]+src=\\\"(?P<filename>[^\">]*)\\\"[^>]*>",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "mlp\\.experts\\.\\d+\\.", dialect = Python);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "mlp\\.experts\\.\\d+\\.", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "<extra_id_\\d+>", dialect = Python);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "<extra_id_\\d+>", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\x1b\\[[\\d;]+m", dialect = Python);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\x1b\\[[\\d;]+m", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "https:\\/\\/api\\.ring\\.com\\/clients_api\\/dings\\/\\d+\\/share/play",
    dialect = Python
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "https:\\/\\/api\\.ring\\.com\\/clients_api\\/dings\\/\\d+\\/share/play",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "%\\(\\w+\\)", dialect = Python);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "%\\(\\w+\\)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "https:\\/\\/api\\.ring\\.com\\/clients_api\\/doorbots\\/\\d+\\/history",
    dialect = Python
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "https:\\/\\/api\\.ring\\.com\\/clients_api\\/doorbots\\/\\d+\\/history",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "parameter of \\w+ must be", dialect = Python);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "parameter of \\w+ must be", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\.\\. \\S+::", dialect = Python);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\.\\. \\S+::", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "https:\\/\\/api\\.ring\\.com\\/clients_api\\/doorbots\\/\\d+\\/health",
    dialect = Python
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "https:\\/\\/api\\.ring\\.com\\/clients_api\\/doorbots\\/\\d+\\/health",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "https:\\/\\/api\\.ring\\.com\\/clients_api\\/chimes\\/\\d+\\/health",
    dialect = Python
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "https:\\/\\/api\\.ring\\.com\\/clients_api\\/chimes\\/\\d+\\/health",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "model\\d+\\.bin", dialect = Python);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "model\\d+\\.bin", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "extends\\s+MethodProvider", dialect = Python);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "extends\\s+MethodProvider", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "%\\([^\\)]+\\)", dialect = Python);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "%\\([^\\)]+\\)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\n[^ \\t]+:", dialect = Python);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\n[^ \\t]+:", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "-arch\\s+ppc", dialect = Python);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "-arch\\s+ppc", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "<img[^>]+src=[\"\\']([^\"\\']+)[\"\\']",
    dialect = Python
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "<img[^>]+src=[\"\\']([^\"\\']+)[\"\\']",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "<div[^>]+trackTitle[\"\\'][^\"\\']+[\"\\']([^\"\\']+)",
    dialect = Python
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "<div[^>]+trackTitle[\"\\'][^\"\\']+[\"\\']([^\"\\']+)",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "<script[^>]+type=[\"\\']application/ld\\+json[\"\\'][^>]*>(.*?)</script>",
    dialect = Python
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "<script[^>]+type=[\"\\']application/ld\\+json[\"\\'][^>]*>(.*?)</script>",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "data:[^;,\\s\\\"']+;base64,[A-Za-z0-9+/=]+",
    dialect = Python
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "data:[^;,\\s\\\"']+;base64,[A-Za-z0-9+/=]+",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\)\\s+where\\s+(.+)", dialect = Python);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\)\\s+where\\s+(.+)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "required_apps\\s+=\\s+(.*)", dialect = Python);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "required_apps\\s+=\\s+(.*)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 6680usize,
        id: "902d4f34234a8bf8",
        pattern: "\\.[^A-Za-z0-9]+",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/pkg_resources/__init__.py#L1584",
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
        index: 15601usize,
        id: "a405e2593bd1398b",
        pattern: "MEDIA:\\S+",
        engine: "Python re",
        url: "https://github.com/leesy3891/delegate_agent/blob/d05a625f840adf5abc882119d13f26c0cb2db39c/agent/context_compressor.py#L236",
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
        index: 3370usize,
        id: "e6706d2e43612b2d",
        pattern: "-[^A-Za-z0-9]+",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/pkg_resources/__init__.py#L1583",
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
        index: 3388usize,
        id: "1a32c6c396790a49",
        pattern: "-arch\\s+\\w+\\s",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/_osx_support.py#L268",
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
        index: 4362usize,
        id: "6ab6d24611295e63",
        pattern: "<a\\s+[^>]*>.*?</a>",
        engine: "Python re",
        url: "https://github.com/fastapi/fastapi/blob/9a8a13f50f710c2f31845182a277a0b6dba8e146/scripts/doc_parsing_utils.py#L23",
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
        index: 7424usize,
        id: "407a2dcc65fa26da",
        pattern: "\\[\\d+ depth=(-?\\d+)\\]",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/ext/imgmath.py#L64",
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
        index: 4355usize,
        id: "eb52b173dbb347c3",
        pattern: "<a[^>]+href=\"(/watch\\?v=[^\"]+)",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/altcensored.py#L98",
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
        index: 13127usize,
        id: "653055c4a18ad677",
        pattern: "bytes [^/]+/([0-9]+)",
        engine: "Python re",
        url: "https://github.com/python-poetry/poetry/blob/5370f1397073fb885f2ad80816d03fc07c81c978/src/poetry/inspection/lazy_wheel.py#L591",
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
        index: 15047usize,
        id: "a57287b915aba550",
        pattern: "checkpoint_\\d+_(\\d+)\\.pt",
        engine: "Python re",
        url: "https://github.com/tencent-ailab/ICML21_OAXE/blob/4184f10427ce28ca056a044960206b87fe7c9d2c/scripts/rm_pt.py#L18",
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
        index: 4364usize,
        id: "51f27176d22cd47c",
        pattern: "<a\\s+href=\"(?P<url>[^\"]+)\"\\s+data-duration=\"\\d+\"\\s+title=\"Download audio directly\">",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/abc.py#L116",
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
        index: 15059usize,
        id: "a1698eaef38e38fd",
        pattern: "<img[^>]+src=\\\"(?P<filename>[^\">]*)\\\"[^>]*>",
        engine: "Python re",
        url: "https://github.com/chromium/chromium/blob/a413695c9e8775c699e00b9011396c77c272419b/tools/grit/grit/gather/chrome_html.py#L55",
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
        index: 13552usize,
        id: "0f800da499da190c",
        pattern: "mlp\\.experts\\.\\d+\\.",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/modeling_gguf_pytorch_utils.py#L404",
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
        index: 15012usize,
        id: "1993be967767f33b",
        pattern: "<extra_id_\\d+>",
        engine: "Python re",
        url: "https://github.com/eric-mitchell/detect-gpt/blob/447d2ce8177004203f42d1da87d7f93a2e31ad52/run.py#L28",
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
        index: 8415usize,
        id: "1e115a40cb225b04",
        pattern: "\\x1b\\[[\\d;]+m",
        engine: "Python re",
        url: "https://github.com/pytest-dev/pytest/blob/6a30f9e5764d106ce5a37e5bb706e797d46e318f/src/_pytest/logging.py#L52",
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
        index: 15551usize,
        id: "2ce90dd321c1f68e",
        pattern: "https:\\/\\/api\\.ring\\.com\\/clients_api\\/dings\\/\\d+\\/share/play",
        engine: "Python re",
        url: "https://github.com/SaicharanKandukuri/core/blob/cfd1f7809f6f6dc3a40682719036f4479c28bbb3/tests/components/ring/conftest.py#L117",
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
        index: 408usize,
        id: "306cdeee9ca13c69",
        pattern: "%\\(\\w+\\)",
        engine: "Python re",
        url: "https://github.com/scrapy/scrapy/blob/eb778e639bef8a497264201f41bc61d014296820/scrapy/utils/log.py#L251",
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
        index: 15548usize,
        id: "578873afa80a839b",
        pattern: "https:\\/\\/api\\.ring\\.com\\/clients_api\\/doorbots\\/\\d+\\/history",
        engine: "Python re",
        url: "https://github.com/SaicharanKandukuri/core/blob/cfd1f7809f6f6dc3a40682719036f4479c28bbb3/tests/components/ring/conftest.py#L101",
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
        index: 13627usize,
        id: "6a6be018d430aff9",
        pattern: "parameter of \\w+ must be",
        engine: "Python re",
        url: "https://github.com/scikit-learn/scikit-learn/blob/a456b324bc68cf86ef4394f36debe83d829fb124/sklearn/utils/_param_validation.py#L224",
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
        index: 6698usize,
        id: "6ca219d4c6bd186f",
        pattern: "\\.\\. \\S+::",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/ext/napoleon/docstring.py#L27",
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
        index: 15549usize,
        id: "756f58fe68ae626b",
        pattern: "https:\\/\\/api\\.ring\\.com\\/clients_api\\/doorbots\\/\\d+\\/health",
        engine: "Python re",
        url: "https://github.com/SaicharanKandukuri/core/blob/cfd1f7809f6f6dc3a40682719036f4479c28bbb3/tests/components/ring/conftest.py#L108",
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
        index: 15550usize,
        id: "9212f10f8ad3ada6",
        pattern: "https:\\/\\/api\\.ring\\.com\\/clients_api\\/chimes\\/\\d+\\/health",
        engine: "Python re",
        url: "https://github.com/SaicharanKandukuri/core/blob/cfd1f7809f6f6dc3a40682719036f4479c28bbb3/tests/components/ring/conftest.py#L113",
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
        index: 13554usize,
        id: "92baae43a161851a",
        pattern: "model\\d+\\.bin",
        engine: "Python re",
        url: "https://github.com/explosion/spaCy/blob/26b4d1dc04a812f426e4bef3e8a1b6f159d6f048/spacy/cli/pretrain.py#L134",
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
        index: 15390usize,
        id: "9858b4cf3a178f6c",
        pattern: "extends\\s+MethodProvider",
        engine: "Python re",
        url: "https://github.com/ProxyLandLLC/Dreambot-MCP-w-Best-Practices-4.0-API/blob/85b11808fc925f47958a31f503147c591ccb3538/tests/validation/test_java_syntax.py#L26",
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
        index: 406usize,
        id: "9c154e02f273c6b9",
        pattern: "%\\([^\\)]+\\)",
        engine: "Python re",
        url: "https://github.com/aio-libs/aiohttp/blob/eb38b3cad06db0111bcfc637fae5bc6dfaa88ae9/aiohttp/worker.py#L237",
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
        index: 8078usize,
        id: "b5efcbd1ff407010",
        pattern: "\\n[^ \\t]+:",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/email/header.py#L52",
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
        index: 3389usize,
        id: "f40b42ab2e1fc28b",
        pattern: "-arch\\s+ppc",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/_osx_support.py#L290",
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
        index: 15143usize,
        id: "a622b30e398f6e37",
        pattern: "<img[^>]+src=[\"\\']([^\"\\']+)[\"\\']",
        engine: "Python re",
        url: "https://github.com/evilgodfahim/mr/blob/2fe942da72f985ab2ad9a929f1cbd31e75252dac/main1.py#L307",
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
        index: 4385usize,
        id: "1ca719cf1533b69b",
        pattern: "<div[^>]+trackTitle[\"\\'][^\"\\']+[\"\\']([^\"\\']+)",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/bandcamp.py#L535",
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
        index: 15471usize,
        id: "cf5c06d96d4af222",
        pattern: "<script[^>]+type=[\"\\']application/ld\\+json[\"\\'][^>]*>(.*?)</script>",
        engine: "Python re",
        url: "https://github.com/SpatariuRares/agente_immobiliare/blob/24694c4113619ebb00c51cba1ec6ecc81284ce4a/plugins/valuta-immobile/core/listing_parser.py#L25",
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
        index: 15298usize,
        id: "f6f112b20c3cc877",
        pattern: "data:[^;,\\s\\\"']+;base64,[A-Za-z0-9+/=]+",
        engine: "Python re",
        url: "https://github.com/odysseus-dev/odysseus-current/blob/142b93ad86073efb24981df385423f58fe5376b1/src/attachment_refs.py#L15",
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
        index: 6554usize,
        id: "293550caeb0a7105",
        pattern: "\\)\\s+where\\s+(.+)",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/dialects/sqlite/base.py#L2964",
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
        index: 15074usize,
        id: "77774a05c6a80051",
        pattern: "required_apps\\s+=\\s+(.*)",
        engine: "Python re",
        url: "https://github.com/frappe/bench/blob/c9d12503d9d7fbfd94086c3de3cd4ac23dd44823/bench/utils/app.py#L205",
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
    fn setup_rust_902d4f34234a8bf8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_902D4F34234A8BF8,
        GROUP_NAME,
        "count_rust_a_za_z0_9_902d4f34234a8bf8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_902d4f34234a8bf8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_902d4f34234a8bf8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_902d4f34234a8bf8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_902d4f34234a8bf8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_902d4f34234a8bf8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_902d4f34234a8bf8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_902d4f34234a8bf8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_902d4f34234a8bf8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_902d4f34234a8bf8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_902d4f34234a8bf8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_902d4f34234a8bf8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_902d4f34234a8bf8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_902d4f34234a8bf8)]
    fn rust_902d4f34234a8bf8(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_902d4f34234a8bf8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_902d4f34234a8bf8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_902D4F34234A8BF8,
        GROUP_NAME,
        "count_rust_a_za_z0_9_902d4f34234a8bf8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_902d4f34234a8bf8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_902d4f34234a8bf8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_902d4f34234a8bf8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_902d4f34234a8bf8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_902d4f34234a8bf8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_902d4f34234a8bf8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_902d4f34234a8bf8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_902d4f34234a8bf8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_902d4f34234a8bf8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_902d4f34234a8bf8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_902d4f34234a8bf8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_902d4f34234a8bf8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_902d4f34234a8bf8)]
    fn reference_902d4f34234a8bf8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_902d4f34234a8bf8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a405e2593bd1398b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A405E2593BD1398B,
        GROUP_NAME,
        "count_python_media_s_a405e2593bd1398b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a405e2593bd1398b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a405e2593bd1398b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a405e2593bd1398b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a405e2593bd1398b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a405e2593bd1398b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a405e2593bd1398b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a405e2593bd1398b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a405e2593bd1398b)]
    #[bench::space_run(args = (8usize), setup = setup_native_a405e2593bd1398b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a405e2593bd1398b)]
    #[bench::alternating(args = (10usize), setup = setup_native_a405e2593bd1398b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a405e2593bd1398b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a405e2593bd1398b)]
    fn native_a405e2593bd1398b(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a405e2593bd1398b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a405e2593bd1398b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A405E2593BD1398B,
        GROUP_NAME,
        "count_rust_media_s_a405e2593bd1398b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a405e2593bd1398b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a405e2593bd1398b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a405e2593bd1398b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a405e2593bd1398b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a405e2593bd1398b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a405e2593bd1398b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a405e2593bd1398b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a405e2593bd1398b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a405e2593bd1398b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a405e2593bd1398b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a405e2593bd1398b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a405e2593bd1398b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a405e2593bd1398b)]
    fn rust_a405e2593bd1398b(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a405e2593bd1398b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a405e2593bd1398b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A405E2593BD1398B,
        GROUP_NAME,
        "count_rust_media_s_a405e2593bd1398b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a405e2593bd1398b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a405e2593bd1398b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a405e2593bd1398b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a405e2593bd1398b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a405e2593bd1398b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a405e2593bd1398b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a405e2593bd1398b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a405e2593bd1398b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a405e2593bd1398b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a405e2593bd1398b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a405e2593bd1398b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a405e2593bd1398b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a405e2593bd1398b)]
    fn reference_a405e2593bd1398b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a405e2593bd1398b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e6706d2e43612b2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E6706D2E43612B2D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_e6706d2e43612b2d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e6706d2e43612b2d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e6706d2e43612b2d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e6706d2e43612b2d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e6706d2e43612b2d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e6706d2e43612b2d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e6706d2e43612b2d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e6706d2e43612b2d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e6706d2e43612b2d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e6706d2e43612b2d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e6706d2e43612b2d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e6706d2e43612b2d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e6706d2e43612b2d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e6706d2e43612b2d)]
    fn rust_e6706d2e43612b2d(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e6706d2e43612b2d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e6706d2e43612b2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E6706D2E43612B2D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_e6706d2e43612b2d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e6706d2e43612b2d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e6706d2e43612b2d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e6706d2e43612b2d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e6706d2e43612b2d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e6706d2e43612b2d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e6706d2e43612b2d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e6706d2e43612b2d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e6706d2e43612b2d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e6706d2e43612b2d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e6706d2e43612b2d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e6706d2e43612b2d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e6706d2e43612b2d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e6706d2e43612b2d)]
    fn reference_e6706d2e43612b2d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e6706d2e43612b2d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1a32c6c396790a49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1A32C6C396790A49,
        GROUP_NAME,
        "count_python_arch_s_w_s_1a32c6c396790a49"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1a32c6c396790a49)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1a32c6c396790a49)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1a32c6c396790a49)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1a32c6c396790a49)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1a32c6c396790a49)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1a32c6c396790a49)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1a32c6c396790a49)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1a32c6c396790a49)]
    #[bench::space_run(args = (8usize), setup = setup_native_1a32c6c396790a49)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1a32c6c396790a49)]
    #[bench::alternating(args = (10usize), setup = setup_native_1a32c6c396790a49)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1a32c6c396790a49)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1a32c6c396790a49)]
    fn native_1a32c6c396790a49(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1a32c6c396790a49"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1a32c6c396790a49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1A32C6C396790A49,
        GROUP_NAME,
        "count_rust_arch_s_w_s_1a32c6c396790a49"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1a32c6c396790a49)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1a32c6c396790a49)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1a32c6c396790a49)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1a32c6c396790a49)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1a32c6c396790a49)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1a32c6c396790a49)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1a32c6c396790a49)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1a32c6c396790a49)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1a32c6c396790a49)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1a32c6c396790a49)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1a32c6c396790a49)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1a32c6c396790a49)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1a32c6c396790a49)]
    fn rust_1a32c6c396790a49(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1a32c6c396790a49"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1a32c6c396790a49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1A32C6C396790A49,
        GROUP_NAME,
        "count_rust_arch_s_w_s_1a32c6c396790a49"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1a32c6c396790a49)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1a32c6c396790a49)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1a32c6c396790a49)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1a32c6c396790a49)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1a32c6c396790a49)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1a32c6c396790a49)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1a32c6c396790a49)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1a32c6c396790a49)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1a32c6c396790a49)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1a32c6c396790a49)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1a32c6c396790a49)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1a32c6c396790a49)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1a32c6c396790a49)]
    fn reference_1a32c6c396790a49(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1a32c6c396790a49"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6ab6d24611295e63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6AB6D24611295E63,
        GROUP_NAME,
        "count_python_a_s_a_6ab6d24611295e63"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6ab6d24611295e63)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6ab6d24611295e63)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6ab6d24611295e63)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6ab6d24611295e63)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6ab6d24611295e63)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6ab6d24611295e63)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6ab6d24611295e63)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6ab6d24611295e63)]
    #[bench::space_run(args = (8usize), setup = setup_native_6ab6d24611295e63)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6ab6d24611295e63)]
    #[bench::alternating(args = (10usize), setup = setup_native_6ab6d24611295e63)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6ab6d24611295e63)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6ab6d24611295e63)]
    fn native_6ab6d24611295e63(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6ab6d24611295e63"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6ab6d24611295e63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6AB6D24611295E63, GROUP_NAME, "count_rust_a_s_a_6ab6d24611295e63")]
    #[bench::empty(args = (0usize), setup = setup_rust_6ab6d24611295e63)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6ab6d24611295e63)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6ab6d24611295e63)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6ab6d24611295e63)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6ab6d24611295e63)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6ab6d24611295e63)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6ab6d24611295e63)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6ab6d24611295e63)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6ab6d24611295e63)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6ab6d24611295e63)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6ab6d24611295e63)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6ab6d24611295e63)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6ab6d24611295e63)]
    fn rust_6ab6d24611295e63(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6ab6d24611295e63"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6ab6d24611295e63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6AB6D24611295E63,
        GROUP_NAME,
        "count_rust_a_s_a_6ab6d24611295e63"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6ab6d24611295e63)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6ab6d24611295e63)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6ab6d24611295e63)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6ab6d24611295e63)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6ab6d24611295e63)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6ab6d24611295e63)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6ab6d24611295e63)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6ab6d24611295e63)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6ab6d24611295e63)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6ab6d24611295e63)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6ab6d24611295e63)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6ab6d24611295e63)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6ab6d24611295e63)]
    fn reference_6ab6d24611295e63(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6ab6d24611295e63"
        );
        std::hint::black_box(result)
    }
    fn setup_native_407a2dcc65fa26da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_407A2DCC65FA26DA,
        GROUP_NAME,
        "count_python_d_depth_d_407a2dcc65fa26da"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_407a2dcc65fa26da)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_407a2dcc65fa26da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_407a2dcc65fa26da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_407a2dcc65fa26da)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_407a2dcc65fa26da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_407a2dcc65fa26da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_407a2dcc65fa26da)]
    #[bench::zero_run(args = (7usize), setup = setup_native_407a2dcc65fa26da)]
    #[bench::space_run(args = (8usize), setup = setup_native_407a2dcc65fa26da)]
    #[bench::newline_run(args = (9usize), setup = setup_native_407a2dcc65fa26da)]
    #[bench::alternating(args = (10usize), setup = setup_native_407a2dcc65fa26da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_407a2dcc65fa26da)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_407a2dcc65fa26da)]
    fn native_407a2dcc65fa26da(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_407a2dcc65fa26da"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_407a2dcc65fa26da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_407A2DCC65FA26DA,
        GROUP_NAME,
        "count_rust_d_depth_d_407a2dcc65fa26da"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_407a2dcc65fa26da)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_407a2dcc65fa26da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_407a2dcc65fa26da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_407a2dcc65fa26da)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_407a2dcc65fa26da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_407a2dcc65fa26da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_407a2dcc65fa26da)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_407a2dcc65fa26da)]
    #[bench::space_run(args = (8usize), setup = setup_rust_407a2dcc65fa26da)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_407a2dcc65fa26da)]
    #[bench::alternating(args = (10usize), setup = setup_rust_407a2dcc65fa26da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_407a2dcc65fa26da)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_407a2dcc65fa26da)]
    fn rust_407a2dcc65fa26da(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_407a2dcc65fa26da"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_407a2dcc65fa26da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_407A2DCC65FA26DA,
        GROUP_NAME,
        "count_rust_d_depth_d_407a2dcc65fa26da"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_407a2dcc65fa26da)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_407a2dcc65fa26da)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_407a2dcc65fa26da)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_407a2dcc65fa26da)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_407a2dcc65fa26da)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_407a2dcc65fa26da)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_407a2dcc65fa26da)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_407a2dcc65fa26da)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_407a2dcc65fa26da)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_407a2dcc65fa26da)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_407a2dcc65fa26da)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_407a2dcc65fa26da)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_407a2dcc65fa26da)]
    fn reference_407a2dcc65fa26da(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_407a2dcc65fa26da"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eb52b173dbb347c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EB52B173DBB347C3,
        GROUP_NAME,
        "count_rust_a_href_watch_v_eb52b173dbb347c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eb52b173dbb347c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eb52b173dbb347c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eb52b173dbb347c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eb52b173dbb347c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eb52b173dbb347c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eb52b173dbb347c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eb52b173dbb347c3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eb52b173dbb347c3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eb52b173dbb347c3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eb52b173dbb347c3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eb52b173dbb347c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eb52b173dbb347c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eb52b173dbb347c3)]
    fn rust_eb52b173dbb347c3(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eb52b173dbb347c3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eb52b173dbb347c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EB52B173DBB347C3,
        GROUP_NAME,
        "count_rust_a_href_watch_v_eb52b173dbb347c3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eb52b173dbb347c3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eb52b173dbb347c3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eb52b173dbb347c3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eb52b173dbb347c3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eb52b173dbb347c3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eb52b173dbb347c3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eb52b173dbb347c3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eb52b173dbb347c3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eb52b173dbb347c3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eb52b173dbb347c3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eb52b173dbb347c3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eb52b173dbb347c3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eb52b173dbb347c3)]
    fn reference_eb52b173dbb347c3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eb52b173dbb347c3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_653055c4a18ad677(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_653055C4A18AD677,
        GROUP_NAME,
        "count_rust_bytes_0_9_653055c4a18ad677"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_653055c4a18ad677)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_653055c4a18ad677)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_653055c4a18ad677)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_653055c4a18ad677)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_653055c4a18ad677)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_653055c4a18ad677)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_653055c4a18ad677)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_653055c4a18ad677)]
    #[bench::space_run(args = (8usize), setup = setup_rust_653055c4a18ad677)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_653055c4a18ad677)]
    #[bench::alternating(args = (10usize), setup = setup_rust_653055c4a18ad677)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_653055c4a18ad677)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_653055c4a18ad677)]
    fn rust_653055c4a18ad677(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_653055c4a18ad677"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_653055c4a18ad677(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_653055C4A18AD677,
        GROUP_NAME,
        "count_rust_bytes_0_9_653055c4a18ad677"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_653055c4a18ad677)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_653055c4a18ad677)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_653055c4a18ad677)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_653055c4a18ad677)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_653055c4a18ad677)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_653055c4a18ad677)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_653055c4a18ad677)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_653055c4a18ad677)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_653055c4a18ad677)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_653055c4a18ad677)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_653055c4a18ad677)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_653055c4a18ad677)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_653055c4a18ad677)]
    fn reference_653055c4a18ad677(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_653055c4a18ad677"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a57287b915aba550(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A57287B915ABA550,
        GROUP_NAME,
        "count_python_checkpoint_d_d_pt_a57287b915aba550"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a57287b915aba550)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a57287b915aba550)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a57287b915aba550)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a57287b915aba550)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a57287b915aba550)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a57287b915aba550)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a57287b915aba550)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a57287b915aba550)]
    #[bench::space_run(args = (8usize), setup = setup_native_a57287b915aba550)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a57287b915aba550)]
    #[bench::alternating(args = (10usize), setup = setup_native_a57287b915aba550)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a57287b915aba550)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a57287b915aba550)]
    fn native_a57287b915aba550(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a57287b915aba550"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a57287b915aba550(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A57287B915ABA550,
        GROUP_NAME,
        "count_rust_checkpoint_d_d_pt_a57287b915aba550"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a57287b915aba550)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a57287b915aba550)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a57287b915aba550)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a57287b915aba550)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a57287b915aba550)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a57287b915aba550)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a57287b915aba550)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a57287b915aba550)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a57287b915aba550)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a57287b915aba550)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a57287b915aba550)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a57287b915aba550)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a57287b915aba550)]
    fn rust_a57287b915aba550(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a57287b915aba550"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a57287b915aba550(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A57287B915ABA550,
        GROUP_NAME,
        "count_rust_checkpoint_d_d_pt_a57287b915aba550"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a57287b915aba550)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a57287b915aba550)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a57287b915aba550)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a57287b915aba550)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a57287b915aba550)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a57287b915aba550)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a57287b915aba550)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a57287b915aba550)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a57287b915aba550)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a57287b915aba550)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a57287b915aba550)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a57287b915aba550)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a57287b915aba550)]
    fn reference_a57287b915aba550(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a57287b915aba550"
        );
        std::hint::black_box(result)
    }
    fn setup_native_51f27176d22cd47c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_51F27176D22CD47C,
        GROUP_NAME,
        "count_python_a_s_href_p_51f27176d22cd47c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_51f27176d22cd47c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_51f27176d22cd47c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_51f27176d22cd47c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_51f27176d22cd47c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_51f27176d22cd47c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_51f27176d22cd47c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_51f27176d22cd47c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_51f27176d22cd47c)]
    #[bench::space_run(args = (8usize), setup = setup_native_51f27176d22cd47c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_51f27176d22cd47c)]
    #[bench::alternating(args = (10usize), setup = setup_native_51f27176d22cd47c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_51f27176d22cd47c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_51f27176d22cd47c)]
    fn native_51f27176d22cd47c(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_51f27176d22cd47c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_51f27176d22cd47c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_51F27176D22CD47C,
        GROUP_NAME,
        "count_rust_a_s_href_p_51f27176d22cd47c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_51f27176d22cd47c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_51f27176d22cd47c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_51f27176d22cd47c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_51f27176d22cd47c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_51f27176d22cd47c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_51f27176d22cd47c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_51f27176d22cd47c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_51f27176d22cd47c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_51f27176d22cd47c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_51f27176d22cd47c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_51f27176d22cd47c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_51f27176d22cd47c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_51f27176d22cd47c)]
    fn rust_51f27176d22cd47c(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_51f27176d22cd47c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_51f27176d22cd47c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_51F27176D22CD47C,
        GROUP_NAME,
        "count_rust_a_s_href_p_51f27176d22cd47c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_51f27176d22cd47c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_51f27176d22cd47c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_51f27176d22cd47c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_51f27176d22cd47c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_51f27176d22cd47c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_51f27176d22cd47c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_51f27176d22cd47c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_51f27176d22cd47c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_51f27176d22cd47c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_51f27176d22cd47c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_51f27176d22cd47c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_51f27176d22cd47c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_51f27176d22cd47c)]
    fn reference_51f27176d22cd47c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_51f27176d22cd47c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a1698eaef38e38fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A1698EAEF38E38FD,
        GROUP_NAME,
        "count_rust_img_src_p_filename_a1698eaef38e38fd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a1698eaef38e38fd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a1698eaef38e38fd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a1698eaef38e38fd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a1698eaef38e38fd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a1698eaef38e38fd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a1698eaef38e38fd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a1698eaef38e38fd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a1698eaef38e38fd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a1698eaef38e38fd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a1698eaef38e38fd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a1698eaef38e38fd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a1698eaef38e38fd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a1698eaef38e38fd)]
    fn rust_a1698eaef38e38fd(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a1698eaef38e38fd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a1698eaef38e38fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A1698EAEF38E38FD,
        GROUP_NAME,
        "count_rust_img_src_p_filename_a1698eaef38e38fd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a1698eaef38e38fd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a1698eaef38e38fd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a1698eaef38e38fd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a1698eaef38e38fd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a1698eaef38e38fd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a1698eaef38e38fd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a1698eaef38e38fd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a1698eaef38e38fd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a1698eaef38e38fd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a1698eaef38e38fd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a1698eaef38e38fd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a1698eaef38e38fd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a1698eaef38e38fd)]
    fn reference_a1698eaef38e38fd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a1698eaef38e38fd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0f800da499da190c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0F800DA499DA190C,
        GROUP_NAME,
        "count_rust_mlp_experts_d_0f800da499da190c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0f800da499da190c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0f800da499da190c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0f800da499da190c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0f800da499da190c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0f800da499da190c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0f800da499da190c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0f800da499da190c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0f800da499da190c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0f800da499da190c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0f800da499da190c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0f800da499da190c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0f800da499da190c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0f800da499da190c)]
    fn rust_0f800da499da190c(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0f800da499da190c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f800da499da190c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F800DA499DA190C,
        GROUP_NAME,
        "count_rust_mlp_experts_d_0f800da499da190c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f800da499da190c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f800da499da190c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f800da499da190c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f800da499da190c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f800da499da190c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f800da499da190c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f800da499da190c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f800da499da190c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f800da499da190c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f800da499da190c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f800da499da190c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f800da499da190c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f800da499da190c)]
    fn reference_0f800da499da190c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f800da499da190c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1993be967767f33b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1993BE967767F33B,
        GROUP_NAME,
        "count_rust_extra_id_d_1993be967767f33b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1993be967767f33b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1993be967767f33b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1993be967767f33b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1993be967767f33b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1993be967767f33b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1993be967767f33b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1993be967767f33b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1993be967767f33b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1993be967767f33b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1993be967767f33b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1993be967767f33b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1993be967767f33b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1993be967767f33b)]
    fn rust_1993be967767f33b(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1993be967767f33b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1993be967767f33b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1993BE967767F33B,
        GROUP_NAME,
        "count_rust_extra_id_d_1993be967767f33b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1993be967767f33b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1993be967767f33b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1993be967767f33b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1993be967767f33b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1993be967767f33b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1993be967767f33b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1993be967767f33b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1993be967767f33b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1993be967767f33b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1993be967767f33b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1993be967767f33b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1993be967767f33b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1993be967767f33b)]
    fn reference_1993be967767f33b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1993be967767f33b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1e115a40cb225b04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1E115A40CB225B04,
        GROUP_NAME,
        "count_rust_x1b_d_m_1e115a40cb225b04"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1e115a40cb225b04)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1e115a40cb225b04)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1e115a40cb225b04)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1e115a40cb225b04)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1e115a40cb225b04)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1e115a40cb225b04)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1e115a40cb225b04)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1e115a40cb225b04)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1e115a40cb225b04)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1e115a40cb225b04)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1e115a40cb225b04)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1e115a40cb225b04)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1e115a40cb225b04)]
    fn rust_1e115a40cb225b04(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1e115a40cb225b04"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1e115a40cb225b04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1E115A40CB225B04,
        GROUP_NAME,
        "count_rust_x1b_d_m_1e115a40cb225b04"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1e115a40cb225b04)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1e115a40cb225b04)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1e115a40cb225b04)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1e115a40cb225b04)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1e115a40cb225b04)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1e115a40cb225b04)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1e115a40cb225b04)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1e115a40cb225b04)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1e115a40cb225b04)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1e115a40cb225b04)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1e115a40cb225b04)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1e115a40cb225b04)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1e115a40cb225b04)]
    fn reference_1e115a40cb225b04(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1e115a40cb225b04"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2ce90dd321c1f68e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2CE90DD321C1F68E,
        GROUP_NAME,
        "count_rust_https_api_ring_com_2ce90dd321c1f68e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2ce90dd321c1f68e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2ce90dd321c1f68e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2ce90dd321c1f68e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2ce90dd321c1f68e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2ce90dd321c1f68e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2ce90dd321c1f68e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2ce90dd321c1f68e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2ce90dd321c1f68e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2ce90dd321c1f68e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2ce90dd321c1f68e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2ce90dd321c1f68e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2ce90dd321c1f68e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2ce90dd321c1f68e)]
    fn rust_2ce90dd321c1f68e(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2ce90dd321c1f68e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2ce90dd321c1f68e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2CE90DD321C1F68E,
        GROUP_NAME,
        "count_rust_https_api_ring_com_2ce90dd321c1f68e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2ce90dd321c1f68e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2ce90dd321c1f68e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2ce90dd321c1f68e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2ce90dd321c1f68e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2ce90dd321c1f68e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2ce90dd321c1f68e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2ce90dd321c1f68e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2ce90dd321c1f68e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2ce90dd321c1f68e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2ce90dd321c1f68e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2ce90dd321c1f68e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2ce90dd321c1f68e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2ce90dd321c1f68e)]
    fn reference_2ce90dd321c1f68e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2ce90dd321c1f68e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_306cdeee9ca13c69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_306CDEEE9CA13C69, GROUP_NAME, "count_python_w_306cdeee9ca13c69")]
    #[bench::empty(args = (0usize), setup = setup_native_306cdeee9ca13c69)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_306cdeee9ca13c69)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_306cdeee9ca13c69)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_306cdeee9ca13c69)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_306cdeee9ca13c69)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_306cdeee9ca13c69)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_306cdeee9ca13c69)]
    #[bench::zero_run(args = (7usize), setup = setup_native_306cdeee9ca13c69)]
    #[bench::space_run(args = (8usize), setup = setup_native_306cdeee9ca13c69)]
    #[bench::newline_run(args = (9usize), setup = setup_native_306cdeee9ca13c69)]
    #[bench::alternating(args = (10usize), setup = setup_native_306cdeee9ca13c69)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_306cdeee9ca13c69)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_306cdeee9ca13c69)]
    fn native_306cdeee9ca13c69(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_306cdeee9ca13c69"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_306cdeee9ca13c69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_306CDEEE9CA13C69, GROUP_NAME, "count_rust_w_306cdeee9ca13c69")]
    #[bench::empty(args = (0usize), setup = setup_rust_306cdeee9ca13c69)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_306cdeee9ca13c69)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_306cdeee9ca13c69)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_306cdeee9ca13c69)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_306cdeee9ca13c69)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_306cdeee9ca13c69)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_306cdeee9ca13c69)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_306cdeee9ca13c69)]
    #[bench::space_run(args = (8usize), setup = setup_rust_306cdeee9ca13c69)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_306cdeee9ca13c69)]
    #[bench::alternating(args = (10usize), setup = setup_rust_306cdeee9ca13c69)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_306cdeee9ca13c69)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_306cdeee9ca13c69)]
    fn rust_306cdeee9ca13c69(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_306cdeee9ca13c69"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_306cdeee9ca13c69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_306CDEEE9CA13C69,
        GROUP_NAME,
        "count_rust_w_306cdeee9ca13c69"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_306cdeee9ca13c69)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_306cdeee9ca13c69)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_306cdeee9ca13c69)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_306cdeee9ca13c69)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_306cdeee9ca13c69)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_306cdeee9ca13c69)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_306cdeee9ca13c69)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_306cdeee9ca13c69)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_306cdeee9ca13c69)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_306cdeee9ca13c69)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_306cdeee9ca13c69)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_306cdeee9ca13c69)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_306cdeee9ca13c69)]
    fn reference_306cdeee9ca13c69(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_306cdeee9ca13c69"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_578873afa80a839b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_578873AFA80A839B,
        GROUP_NAME,
        "count_rust_https_api_ring_com_578873afa80a839b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_578873afa80a839b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_578873afa80a839b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_578873afa80a839b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_578873afa80a839b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_578873afa80a839b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_578873afa80a839b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_578873afa80a839b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_578873afa80a839b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_578873afa80a839b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_578873afa80a839b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_578873afa80a839b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_578873afa80a839b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_578873afa80a839b)]
    fn rust_578873afa80a839b(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_578873afa80a839b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_578873afa80a839b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_578873AFA80A839B,
        GROUP_NAME,
        "count_rust_https_api_ring_com_578873afa80a839b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_578873afa80a839b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_578873afa80a839b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_578873afa80a839b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_578873afa80a839b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_578873afa80a839b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_578873afa80a839b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_578873afa80a839b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_578873afa80a839b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_578873afa80a839b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_578873afa80a839b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_578873afa80a839b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_578873afa80a839b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_578873afa80a839b)]
    fn reference_578873afa80a839b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_578873afa80a839b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6a6be018d430aff9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6A6BE018D430AFF9,
        GROUP_NAME,
        "count_python_parameter_of_w_must_6a6be018d430aff9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6a6be018d430aff9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6a6be018d430aff9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6a6be018d430aff9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6a6be018d430aff9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6a6be018d430aff9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6a6be018d430aff9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6a6be018d430aff9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6a6be018d430aff9)]
    #[bench::space_run(args = (8usize), setup = setup_native_6a6be018d430aff9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6a6be018d430aff9)]
    #[bench::alternating(args = (10usize), setup = setup_native_6a6be018d430aff9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6a6be018d430aff9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6a6be018d430aff9)]
    fn native_6a6be018d430aff9(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6a6be018d430aff9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6a6be018d430aff9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6A6BE018D430AFF9,
        GROUP_NAME,
        "count_rust_parameter_of_w_must_6a6be018d430aff9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6a6be018d430aff9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6a6be018d430aff9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6a6be018d430aff9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6a6be018d430aff9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6a6be018d430aff9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6a6be018d430aff9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6a6be018d430aff9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6a6be018d430aff9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6a6be018d430aff9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6a6be018d430aff9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6a6be018d430aff9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6a6be018d430aff9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6a6be018d430aff9)]
    fn rust_6a6be018d430aff9(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6a6be018d430aff9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a6be018d430aff9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A6BE018D430AFF9,
        GROUP_NAME,
        "count_rust_parameter_of_w_must_6a6be018d430aff9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a6be018d430aff9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a6be018d430aff9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a6be018d430aff9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a6be018d430aff9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a6be018d430aff9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a6be018d430aff9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a6be018d430aff9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a6be018d430aff9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a6be018d430aff9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a6be018d430aff9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a6be018d430aff9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a6be018d430aff9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a6be018d430aff9)]
    fn reference_6a6be018d430aff9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a6be018d430aff9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6ca219d4c6bd186f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_6CA219D4C6BD186F, GROUP_NAME, "count_python_s_6ca219d4c6bd186f")]
    #[bench::empty(args = (0usize), setup = setup_native_6ca219d4c6bd186f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6ca219d4c6bd186f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6ca219d4c6bd186f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6ca219d4c6bd186f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6ca219d4c6bd186f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6ca219d4c6bd186f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6ca219d4c6bd186f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6ca219d4c6bd186f)]
    #[bench::space_run(args = (8usize), setup = setup_native_6ca219d4c6bd186f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6ca219d4c6bd186f)]
    #[bench::alternating(args = (10usize), setup = setup_native_6ca219d4c6bd186f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6ca219d4c6bd186f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6ca219d4c6bd186f)]
    fn native_6ca219d4c6bd186f(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6ca219d4c6bd186f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6ca219d4c6bd186f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6CA219D4C6BD186F, GROUP_NAME, "count_rust_s_6ca219d4c6bd186f")]
    #[bench::empty(args = (0usize), setup = setup_rust_6ca219d4c6bd186f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6ca219d4c6bd186f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6ca219d4c6bd186f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6ca219d4c6bd186f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6ca219d4c6bd186f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6ca219d4c6bd186f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6ca219d4c6bd186f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6ca219d4c6bd186f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6ca219d4c6bd186f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6ca219d4c6bd186f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6ca219d4c6bd186f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6ca219d4c6bd186f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6ca219d4c6bd186f)]
    fn rust_6ca219d4c6bd186f(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6ca219d4c6bd186f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6ca219d4c6bd186f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6CA219D4C6BD186F,
        GROUP_NAME,
        "count_rust_s_6ca219d4c6bd186f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6ca219d4c6bd186f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6ca219d4c6bd186f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6ca219d4c6bd186f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6ca219d4c6bd186f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6ca219d4c6bd186f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6ca219d4c6bd186f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6ca219d4c6bd186f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6ca219d4c6bd186f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6ca219d4c6bd186f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6ca219d4c6bd186f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6ca219d4c6bd186f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6ca219d4c6bd186f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6ca219d4c6bd186f)]
    fn reference_6ca219d4c6bd186f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6ca219d4c6bd186f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_756f58fe68ae626b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_756F58FE68AE626B,
        GROUP_NAME,
        "count_rust_https_api_ring_com_756f58fe68ae626b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_756f58fe68ae626b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_756f58fe68ae626b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_756f58fe68ae626b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_756f58fe68ae626b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_756f58fe68ae626b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_756f58fe68ae626b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_756f58fe68ae626b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_756f58fe68ae626b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_756f58fe68ae626b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_756f58fe68ae626b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_756f58fe68ae626b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_756f58fe68ae626b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_756f58fe68ae626b)]
    fn rust_756f58fe68ae626b(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_756f58fe68ae626b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_756f58fe68ae626b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_756F58FE68AE626B,
        GROUP_NAME,
        "count_rust_https_api_ring_com_756f58fe68ae626b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_756f58fe68ae626b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_756f58fe68ae626b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_756f58fe68ae626b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_756f58fe68ae626b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_756f58fe68ae626b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_756f58fe68ae626b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_756f58fe68ae626b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_756f58fe68ae626b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_756f58fe68ae626b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_756f58fe68ae626b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_756f58fe68ae626b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_756f58fe68ae626b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_756f58fe68ae626b)]
    fn reference_756f58fe68ae626b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_756f58fe68ae626b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9212f10f8ad3ada6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9212F10F8AD3ADA6,
        GROUP_NAME,
        "count_rust_https_api_ring_com_9212f10f8ad3ada6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9212f10f8ad3ada6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9212f10f8ad3ada6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9212f10f8ad3ada6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9212f10f8ad3ada6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9212f10f8ad3ada6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9212f10f8ad3ada6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9212f10f8ad3ada6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9212f10f8ad3ada6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9212f10f8ad3ada6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9212f10f8ad3ada6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9212f10f8ad3ada6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9212f10f8ad3ada6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9212f10f8ad3ada6)]
    fn rust_9212f10f8ad3ada6(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9212f10f8ad3ada6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9212f10f8ad3ada6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9212F10F8AD3ADA6,
        GROUP_NAME,
        "count_rust_https_api_ring_com_9212f10f8ad3ada6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9212f10f8ad3ada6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9212f10f8ad3ada6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9212f10f8ad3ada6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9212f10f8ad3ada6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9212f10f8ad3ada6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9212f10f8ad3ada6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9212f10f8ad3ada6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9212f10f8ad3ada6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9212f10f8ad3ada6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9212f10f8ad3ada6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9212f10f8ad3ada6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9212f10f8ad3ada6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9212f10f8ad3ada6)]
    fn reference_9212f10f8ad3ada6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9212f10f8ad3ada6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_92baae43a161851a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_92BAAE43A161851A,
        GROUP_NAME,
        "count_rust_model_d_bin_92baae43a161851a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_92baae43a161851a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_92baae43a161851a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_92baae43a161851a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_92baae43a161851a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_92baae43a161851a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_92baae43a161851a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_92baae43a161851a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_92baae43a161851a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_92baae43a161851a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_92baae43a161851a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_92baae43a161851a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_92baae43a161851a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_92baae43a161851a)]
    fn rust_92baae43a161851a(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_92baae43a161851a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_92baae43a161851a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_92BAAE43A161851A,
        GROUP_NAME,
        "count_rust_model_d_bin_92baae43a161851a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_92baae43a161851a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_92baae43a161851a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_92baae43a161851a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_92baae43a161851a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_92baae43a161851a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_92baae43a161851a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_92baae43a161851a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_92baae43a161851a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_92baae43a161851a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_92baae43a161851a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_92baae43a161851a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_92baae43a161851a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_92baae43a161851a)]
    fn reference_92baae43a161851a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_92baae43a161851a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9858b4cf3a178f6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9858B4CF3A178F6C,
        GROUP_NAME,
        "count_python_extends_s_methodprovider_9858b4cf3a178f6c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9858b4cf3a178f6c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9858b4cf3a178f6c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9858b4cf3a178f6c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9858b4cf3a178f6c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9858b4cf3a178f6c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9858b4cf3a178f6c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9858b4cf3a178f6c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9858b4cf3a178f6c)]
    #[bench::space_run(args = (8usize), setup = setup_native_9858b4cf3a178f6c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9858b4cf3a178f6c)]
    #[bench::alternating(args = (10usize), setup = setup_native_9858b4cf3a178f6c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9858b4cf3a178f6c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9858b4cf3a178f6c)]
    fn native_9858b4cf3a178f6c(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9858b4cf3a178f6c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9858b4cf3a178f6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9858B4CF3A178F6C,
        GROUP_NAME,
        "count_rust_extends_s_methodprovider_9858b4cf3a178f6c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9858b4cf3a178f6c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9858b4cf3a178f6c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9858b4cf3a178f6c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9858b4cf3a178f6c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9858b4cf3a178f6c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9858b4cf3a178f6c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9858b4cf3a178f6c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9858b4cf3a178f6c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9858b4cf3a178f6c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9858b4cf3a178f6c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9858b4cf3a178f6c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9858b4cf3a178f6c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9858b4cf3a178f6c)]
    fn rust_9858b4cf3a178f6c(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9858b4cf3a178f6c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9858b4cf3a178f6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9858B4CF3A178F6C,
        GROUP_NAME,
        "count_rust_extends_s_methodprovider_9858b4cf3a178f6c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9858b4cf3a178f6c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9858b4cf3a178f6c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9858b4cf3a178f6c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9858b4cf3a178f6c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9858b4cf3a178f6c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9858b4cf3a178f6c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9858b4cf3a178f6c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9858b4cf3a178f6c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9858b4cf3a178f6c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9858b4cf3a178f6c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9858b4cf3a178f6c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9858b4cf3a178f6c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9858b4cf3a178f6c)]
    fn reference_9858b4cf3a178f6c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9858b4cf3a178f6c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9c154e02f273c6b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9C154E02F273C6B9,
        GROUP_NAME,
        "count_rust_pattern_9c154e02f273c6b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9c154e02f273c6b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9c154e02f273c6b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9c154e02f273c6b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9c154e02f273c6b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9c154e02f273c6b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9c154e02f273c6b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9c154e02f273c6b9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9c154e02f273c6b9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9c154e02f273c6b9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9c154e02f273c6b9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9c154e02f273c6b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9c154e02f273c6b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9c154e02f273c6b9)]
    fn rust_9c154e02f273c6b9(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9c154e02f273c6b9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9c154e02f273c6b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9C154E02F273C6B9,
        GROUP_NAME,
        "count_rust_pattern_9c154e02f273c6b9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9c154e02f273c6b9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9c154e02f273c6b9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9c154e02f273c6b9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9c154e02f273c6b9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9c154e02f273c6b9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9c154e02f273c6b9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9c154e02f273c6b9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9c154e02f273c6b9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9c154e02f273c6b9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9c154e02f273c6b9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9c154e02f273c6b9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9c154e02f273c6b9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9c154e02f273c6b9)]
    fn reference_9c154e02f273c6b9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9c154e02f273c6b9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b5efcbd1ff407010(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B5EFCBD1FF407010, GROUP_NAME, "count_rust_n_t_b5efcbd1ff407010")]
    #[bench::empty(args = (0usize), setup = setup_rust_b5efcbd1ff407010)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b5efcbd1ff407010)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b5efcbd1ff407010)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b5efcbd1ff407010)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b5efcbd1ff407010)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b5efcbd1ff407010)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b5efcbd1ff407010)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b5efcbd1ff407010)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b5efcbd1ff407010)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b5efcbd1ff407010)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b5efcbd1ff407010)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b5efcbd1ff407010)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b5efcbd1ff407010)]
    fn rust_b5efcbd1ff407010(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b5efcbd1ff407010"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b5efcbd1ff407010(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B5EFCBD1FF407010,
        GROUP_NAME,
        "count_rust_n_t_b5efcbd1ff407010"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b5efcbd1ff407010)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b5efcbd1ff407010)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b5efcbd1ff407010)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b5efcbd1ff407010)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b5efcbd1ff407010)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b5efcbd1ff407010)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b5efcbd1ff407010)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b5efcbd1ff407010)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b5efcbd1ff407010)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b5efcbd1ff407010)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b5efcbd1ff407010)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b5efcbd1ff407010)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b5efcbd1ff407010)]
    fn reference_b5efcbd1ff407010(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b5efcbd1ff407010"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f40b42ab2e1fc28b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F40B42AB2E1FC28B,
        GROUP_NAME,
        "count_python_arch_s_ppc_f40b42ab2e1fc28b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f40b42ab2e1fc28b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f40b42ab2e1fc28b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f40b42ab2e1fc28b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f40b42ab2e1fc28b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f40b42ab2e1fc28b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f40b42ab2e1fc28b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f40b42ab2e1fc28b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f40b42ab2e1fc28b)]
    #[bench::space_run(args = (8usize), setup = setup_native_f40b42ab2e1fc28b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f40b42ab2e1fc28b)]
    #[bench::alternating(args = (10usize), setup = setup_native_f40b42ab2e1fc28b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f40b42ab2e1fc28b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f40b42ab2e1fc28b)]
    fn native_f40b42ab2e1fc28b(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f40b42ab2e1fc28b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f40b42ab2e1fc28b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F40B42AB2E1FC28B,
        GROUP_NAME,
        "count_rust_arch_s_ppc_f40b42ab2e1fc28b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f40b42ab2e1fc28b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f40b42ab2e1fc28b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f40b42ab2e1fc28b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f40b42ab2e1fc28b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f40b42ab2e1fc28b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f40b42ab2e1fc28b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f40b42ab2e1fc28b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f40b42ab2e1fc28b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f40b42ab2e1fc28b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f40b42ab2e1fc28b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f40b42ab2e1fc28b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f40b42ab2e1fc28b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f40b42ab2e1fc28b)]
    fn rust_f40b42ab2e1fc28b(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f40b42ab2e1fc28b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f40b42ab2e1fc28b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F40B42AB2E1FC28B,
        GROUP_NAME,
        "count_rust_arch_s_ppc_f40b42ab2e1fc28b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f40b42ab2e1fc28b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f40b42ab2e1fc28b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f40b42ab2e1fc28b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f40b42ab2e1fc28b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f40b42ab2e1fc28b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f40b42ab2e1fc28b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f40b42ab2e1fc28b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f40b42ab2e1fc28b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f40b42ab2e1fc28b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f40b42ab2e1fc28b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f40b42ab2e1fc28b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f40b42ab2e1fc28b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f40b42ab2e1fc28b)]
    fn reference_f40b42ab2e1fc28b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f40b42ab2e1fc28b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a622b30e398f6e37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A622B30E398F6E37,
        GROUP_NAME,
        "count_rust_img_src_a622b30e398f6e37"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a622b30e398f6e37)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a622b30e398f6e37)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a622b30e398f6e37)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a622b30e398f6e37)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a622b30e398f6e37)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a622b30e398f6e37)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a622b30e398f6e37)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a622b30e398f6e37)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a622b30e398f6e37)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a622b30e398f6e37)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a622b30e398f6e37)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a622b30e398f6e37)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a622b30e398f6e37)]
    fn rust_a622b30e398f6e37(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a622b30e398f6e37"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a622b30e398f6e37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A622B30E398F6E37,
        GROUP_NAME,
        "count_rust_img_src_a622b30e398f6e37"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a622b30e398f6e37)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a622b30e398f6e37)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a622b30e398f6e37)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a622b30e398f6e37)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a622b30e398f6e37)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a622b30e398f6e37)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a622b30e398f6e37)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a622b30e398f6e37)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a622b30e398f6e37)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a622b30e398f6e37)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a622b30e398f6e37)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a622b30e398f6e37)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a622b30e398f6e37)]
    fn reference_a622b30e398f6e37(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a622b30e398f6e37"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1ca719cf1533b69b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1CA719CF1533B69B,
        GROUP_NAME,
        "count_python_div_tracktitle_1ca719cf1533b69b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1ca719cf1533b69b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1ca719cf1533b69b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1ca719cf1533b69b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1ca719cf1533b69b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1ca719cf1533b69b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1ca719cf1533b69b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1ca719cf1533b69b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1ca719cf1533b69b)]
    #[bench::space_run(args = (8usize), setup = setup_native_1ca719cf1533b69b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1ca719cf1533b69b)]
    #[bench::alternating(args = (10usize), setup = setup_native_1ca719cf1533b69b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1ca719cf1533b69b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1ca719cf1533b69b)]
    fn native_1ca719cf1533b69b(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1ca719cf1533b69b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1ca719cf1533b69b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1CA719CF1533B69B,
        GROUP_NAME,
        "count_rust_div_tracktitle_1ca719cf1533b69b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1ca719cf1533b69b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1ca719cf1533b69b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1ca719cf1533b69b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1ca719cf1533b69b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1ca719cf1533b69b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1ca719cf1533b69b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1ca719cf1533b69b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1ca719cf1533b69b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1ca719cf1533b69b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1ca719cf1533b69b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1ca719cf1533b69b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1ca719cf1533b69b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1ca719cf1533b69b)]
    fn rust_1ca719cf1533b69b(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1ca719cf1533b69b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1ca719cf1533b69b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1CA719CF1533B69B,
        GROUP_NAME,
        "count_rust_div_tracktitle_1ca719cf1533b69b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1ca719cf1533b69b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1ca719cf1533b69b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1ca719cf1533b69b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1ca719cf1533b69b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1ca719cf1533b69b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1ca719cf1533b69b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1ca719cf1533b69b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1ca719cf1533b69b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1ca719cf1533b69b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1ca719cf1533b69b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1ca719cf1533b69b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1ca719cf1533b69b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1ca719cf1533b69b)]
    fn reference_1ca719cf1533b69b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1ca719cf1533b69b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf5c06d96d4af222(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CF5C06D96D4AF222,
        GROUP_NAME,
        "count_rust_script_type_application_ld_cf5c06d96d4af222"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cf5c06d96d4af222)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf5c06d96d4af222)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf5c06d96d4af222)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf5c06d96d4af222)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf5c06d96d4af222)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf5c06d96d4af222)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf5c06d96d4af222)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf5c06d96d4af222)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf5c06d96d4af222)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf5c06d96d4af222)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf5c06d96d4af222)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf5c06d96d4af222)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf5c06d96d4af222)]
    fn rust_cf5c06d96d4af222(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf5c06d96d4af222"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf5c06d96d4af222(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF5C06D96D4AF222,
        GROUP_NAME,
        "count_rust_script_type_application_ld_cf5c06d96d4af222"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf5c06d96d4af222)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf5c06d96d4af222)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf5c06d96d4af222)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf5c06d96d4af222)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf5c06d96d4af222)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf5c06d96d4af222)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf5c06d96d4af222)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf5c06d96d4af222)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf5c06d96d4af222)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf5c06d96d4af222)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf5c06d96d4af222)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf5c06d96d4af222)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf5c06d96d4af222)]
    fn reference_cf5c06d96d4af222(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf5c06d96d4af222"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f6f112b20c3cc877(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F6F112B20C3CC877,
        GROUP_NAME,
        "count_python_data_s_base64_a_f6f112b20c3cc877"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f6f112b20c3cc877)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f6f112b20c3cc877)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f6f112b20c3cc877)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f6f112b20c3cc877)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f6f112b20c3cc877)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f6f112b20c3cc877)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f6f112b20c3cc877)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f6f112b20c3cc877)]
    #[bench::space_run(args = (8usize), setup = setup_native_f6f112b20c3cc877)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f6f112b20c3cc877)]
    #[bench::alternating(args = (10usize), setup = setup_native_f6f112b20c3cc877)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f6f112b20c3cc877)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f6f112b20c3cc877)]
    fn native_f6f112b20c3cc877(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f6f112b20c3cc877"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f6f112b20c3cc877(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F6F112B20C3CC877,
        GROUP_NAME,
        "count_rust_data_s_base64_a_f6f112b20c3cc877"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f6f112b20c3cc877)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f6f112b20c3cc877)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f6f112b20c3cc877)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f6f112b20c3cc877)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f6f112b20c3cc877)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f6f112b20c3cc877)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f6f112b20c3cc877)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f6f112b20c3cc877)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f6f112b20c3cc877)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f6f112b20c3cc877)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f6f112b20c3cc877)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f6f112b20c3cc877)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f6f112b20c3cc877)]
    fn rust_f6f112b20c3cc877(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f6f112b20c3cc877"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f6f112b20c3cc877(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F6F112B20C3CC877,
        GROUP_NAME,
        "count_rust_data_s_base64_a_f6f112b20c3cc877"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f6f112b20c3cc877)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f6f112b20c3cc877)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f6f112b20c3cc877)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f6f112b20c3cc877)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f6f112b20c3cc877)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f6f112b20c3cc877)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f6f112b20c3cc877)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f6f112b20c3cc877)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f6f112b20c3cc877)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f6f112b20c3cc877)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f6f112b20c3cc877)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f6f112b20c3cc877)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f6f112b20c3cc877)]
    fn reference_f6f112b20c3cc877(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f6f112b20c3cc877"
        );
        std::hint::black_box(result)
    }
    fn setup_native_293550caeb0a7105(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_293550CAEB0A7105,
        GROUP_NAME,
        "count_python_s_where_s_293550caeb0a7105"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_293550caeb0a7105)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_293550caeb0a7105)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_293550caeb0a7105)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_293550caeb0a7105)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_293550caeb0a7105)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_293550caeb0a7105)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_293550caeb0a7105)]
    #[bench::zero_run(args = (7usize), setup = setup_native_293550caeb0a7105)]
    #[bench::space_run(args = (8usize), setup = setup_native_293550caeb0a7105)]
    #[bench::newline_run(args = (9usize), setup = setup_native_293550caeb0a7105)]
    #[bench::alternating(args = (10usize), setup = setup_native_293550caeb0a7105)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_293550caeb0a7105)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_293550caeb0a7105)]
    fn native_293550caeb0a7105(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_293550caeb0a7105"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_293550caeb0a7105(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_293550CAEB0A7105,
        GROUP_NAME,
        "count_rust_s_where_s_293550caeb0a7105"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_293550caeb0a7105)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_293550caeb0a7105)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_293550caeb0a7105)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_293550caeb0a7105)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_293550caeb0a7105)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_293550caeb0a7105)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_293550caeb0a7105)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_293550caeb0a7105)]
    #[bench::space_run(args = (8usize), setup = setup_rust_293550caeb0a7105)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_293550caeb0a7105)]
    #[bench::alternating(args = (10usize), setup = setup_rust_293550caeb0a7105)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_293550caeb0a7105)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_293550caeb0a7105)]
    fn rust_293550caeb0a7105(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_293550caeb0a7105"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_293550caeb0a7105(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_293550CAEB0A7105,
        GROUP_NAME,
        "count_rust_s_where_s_293550caeb0a7105"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_293550caeb0a7105)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_293550caeb0a7105)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_293550caeb0a7105)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_293550caeb0a7105)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_293550caeb0a7105)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_293550caeb0a7105)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_293550caeb0a7105)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_293550caeb0a7105)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_293550caeb0a7105)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_293550caeb0a7105)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_293550caeb0a7105)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_293550caeb0a7105)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_293550caeb0a7105)]
    fn reference_293550caeb0a7105(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_293550caeb0a7105"
        );
        std::hint::black_box(result)
    }
    fn setup_native_77774a05c6a80051(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_77774A05C6A80051,
        GROUP_NAME,
        "count_python_required_apps_s_s_77774a05c6a80051"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_77774a05c6a80051)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_77774a05c6a80051)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_77774a05c6a80051)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_77774a05c6a80051)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_77774a05c6a80051)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_77774a05c6a80051)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_77774a05c6a80051)]
    #[bench::zero_run(args = (7usize), setup = setup_native_77774a05c6a80051)]
    #[bench::space_run(args = (8usize), setup = setup_native_77774a05c6a80051)]
    #[bench::newline_run(args = (9usize), setup = setup_native_77774a05c6a80051)]
    #[bench::alternating(args = (10usize), setup = setup_native_77774a05c6a80051)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_77774a05c6a80051)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_77774a05c6a80051)]
    fn native_77774a05c6a80051(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_77774a05c6a80051"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_77774a05c6a80051(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_77774A05C6A80051,
        GROUP_NAME,
        "count_rust_required_apps_s_s_77774a05c6a80051"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_77774a05c6a80051)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_77774a05c6a80051)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_77774a05c6a80051)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_77774a05c6a80051)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_77774a05c6a80051)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_77774a05c6a80051)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_77774a05c6a80051)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_77774a05c6a80051)]
    #[bench::space_run(args = (8usize), setup = setup_rust_77774a05c6a80051)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_77774a05c6a80051)]
    #[bench::alternating(args = (10usize), setup = setup_rust_77774a05c6a80051)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_77774a05c6a80051)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_77774a05c6a80051)]
    fn rust_77774a05c6a80051(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_77774a05c6a80051"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_77774a05c6a80051(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_77774A05C6A80051,
        GROUP_NAME,
        "count_rust_required_apps_s_s_77774a05c6a80051"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_77774a05c6a80051)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_77774a05c6a80051)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_77774a05c6a80051)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_77774a05c6a80051)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_77774a05c6a80051)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_77774a05c6a80051)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_77774a05c6a80051)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_77774a05c6a80051)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_77774a05c6a80051)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_77774a05c6a80051)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_77774a05c6a80051)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_77774a05c6a80051)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_77774a05c6a80051)]
    fn reference_77774a05c6a80051(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_77774a05c6a80051"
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
                criterion::BenchmarkId::new(RUST_902D4F34234A8BF8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_902d4f34234a8bf8(regime);
                    bencher.iter(|| rust_902d4f34234a8bf8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_902D4F34234A8BF8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_902d4f34234a8bf8(regime);
                    bencher.iter(|| reference_902d4f34234a8bf8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A405E2593BD1398B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a405e2593bd1398b(regime);
                    bencher.iter(|| native_a405e2593bd1398b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A405E2593BD1398B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a405e2593bd1398b(regime);
                    bencher.iter(|| rust_a405e2593bd1398b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A405E2593BD1398B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a405e2593bd1398b(regime);
                    bencher.iter(|| reference_a405e2593bd1398b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E6706D2E43612B2D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e6706d2e43612b2d(regime);
                    bencher.iter(|| rust_e6706d2e43612b2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E6706D2E43612B2D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e6706d2e43612b2d(regime);
                    bencher.iter(|| reference_e6706d2e43612b2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1A32C6C396790A49.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1a32c6c396790a49(regime);
                    bencher.iter(|| native_1a32c6c396790a49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1A32C6C396790A49.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1a32c6c396790a49(regime);
                    bencher.iter(|| rust_1a32c6c396790a49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1A32C6C396790A49.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1a32c6c396790a49(regime);
                    bencher.iter(|| reference_1a32c6c396790a49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6AB6D24611295E63.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6ab6d24611295e63(regime);
                    bencher.iter(|| native_6ab6d24611295e63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6AB6D24611295E63.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6ab6d24611295e63(regime);
                    bencher.iter(|| rust_6ab6d24611295e63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6AB6D24611295E63.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6ab6d24611295e63(regime);
                    bencher.iter(|| reference_6ab6d24611295e63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_407A2DCC65FA26DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_407a2dcc65fa26da(regime);
                    bencher.iter(|| native_407a2dcc65fa26da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_407A2DCC65FA26DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_407a2dcc65fa26da(regime);
                    bencher.iter(|| rust_407a2dcc65fa26da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_407A2DCC65FA26DA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_407a2dcc65fa26da(regime);
                    bencher.iter(|| reference_407a2dcc65fa26da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EB52B173DBB347C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eb52b173dbb347c3(regime);
                    bencher.iter(|| rust_eb52b173dbb347c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EB52B173DBB347C3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eb52b173dbb347c3(regime);
                    bencher.iter(|| reference_eb52b173dbb347c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_653055C4A18AD677.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_653055c4a18ad677(regime);
                    bencher.iter(|| rust_653055c4a18ad677(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_653055C4A18AD677.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_653055c4a18ad677(regime);
                    bencher.iter(|| reference_653055c4a18ad677(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A57287B915ABA550.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a57287b915aba550(regime);
                    bencher.iter(|| native_a57287b915aba550(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A57287B915ABA550.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a57287b915aba550(regime);
                    bencher.iter(|| rust_a57287b915aba550(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A57287B915ABA550.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a57287b915aba550(regime);
                    bencher.iter(|| reference_a57287b915aba550(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_51F27176D22CD47C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_51f27176d22cd47c(regime);
                    bencher.iter(|| native_51f27176d22cd47c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_51F27176D22CD47C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_51f27176d22cd47c(regime);
                    bencher.iter(|| rust_51f27176d22cd47c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_51F27176D22CD47C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_51f27176d22cd47c(regime);
                    bencher.iter(|| reference_51f27176d22cd47c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A1698EAEF38E38FD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a1698eaef38e38fd(regime);
                    bencher.iter(|| rust_a1698eaef38e38fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A1698EAEF38E38FD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a1698eaef38e38fd(regime);
                    bencher.iter(|| reference_a1698eaef38e38fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0F800DA499DA190C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0f800da499da190c(regime);
                    bencher.iter(|| rust_0f800da499da190c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F800DA499DA190C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f800da499da190c(regime);
                    bencher.iter(|| reference_0f800da499da190c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1993BE967767F33B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1993be967767f33b(regime);
                    bencher.iter(|| rust_1993be967767f33b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1993BE967767F33B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1993be967767f33b(regime);
                    bencher.iter(|| reference_1993be967767f33b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1E115A40CB225B04.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1e115a40cb225b04(regime);
                    bencher.iter(|| rust_1e115a40cb225b04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1E115A40CB225B04.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1e115a40cb225b04(regime);
                    bencher.iter(|| reference_1e115a40cb225b04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2CE90DD321C1F68E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2ce90dd321c1f68e(regime);
                    bencher.iter(|| rust_2ce90dd321c1f68e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2CE90DD321C1F68E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2ce90dd321c1f68e(regime);
                    bencher.iter(|| reference_2ce90dd321c1f68e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_306CDEEE9CA13C69.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_306cdeee9ca13c69(regime);
                    bencher.iter(|| native_306cdeee9ca13c69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_306CDEEE9CA13C69.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_306cdeee9ca13c69(regime);
                    bencher.iter(|| rust_306cdeee9ca13c69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_306CDEEE9CA13C69.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_306cdeee9ca13c69(regime);
                    bencher.iter(|| reference_306cdeee9ca13c69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_578873AFA80A839B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_578873afa80a839b(regime);
                    bencher.iter(|| rust_578873afa80a839b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_578873AFA80A839B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_578873afa80a839b(regime);
                    bencher.iter(|| reference_578873afa80a839b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6A6BE018D430AFF9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6a6be018d430aff9(regime);
                    bencher.iter(|| native_6a6be018d430aff9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6A6BE018D430AFF9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6a6be018d430aff9(regime);
                    bencher.iter(|| rust_6a6be018d430aff9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A6BE018D430AFF9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a6be018d430aff9(regime);
                    bencher.iter(|| reference_6a6be018d430aff9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6CA219D4C6BD186F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6ca219d4c6bd186f(regime);
                    bencher.iter(|| native_6ca219d4c6bd186f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6CA219D4C6BD186F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6ca219d4c6bd186f(regime);
                    bencher.iter(|| rust_6ca219d4c6bd186f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6CA219D4C6BD186F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6ca219d4c6bd186f(regime);
                    bencher.iter(|| reference_6ca219d4c6bd186f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_756F58FE68AE626B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_756f58fe68ae626b(regime);
                    bencher.iter(|| rust_756f58fe68ae626b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_756F58FE68AE626B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_756f58fe68ae626b(regime);
                    bencher.iter(|| reference_756f58fe68ae626b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9212F10F8AD3ADA6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9212f10f8ad3ada6(regime);
                    bencher.iter(|| rust_9212f10f8ad3ada6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9212F10F8AD3ADA6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9212f10f8ad3ada6(regime);
                    bencher.iter(|| reference_9212f10f8ad3ada6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_92BAAE43A161851A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_92baae43a161851a(regime);
                    bencher.iter(|| rust_92baae43a161851a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_92BAAE43A161851A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_92baae43a161851a(regime);
                    bencher.iter(|| reference_92baae43a161851a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9858B4CF3A178F6C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9858b4cf3a178f6c(regime);
                    bencher.iter(|| native_9858b4cf3a178f6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9858B4CF3A178F6C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9858b4cf3a178f6c(regime);
                    bencher.iter(|| rust_9858b4cf3a178f6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9858B4CF3A178F6C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9858b4cf3a178f6c(regime);
                    bencher.iter(|| reference_9858b4cf3a178f6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9C154E02F273C6B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9c154e02f273c6b9(regime);
                    bencher.iter(|| rust_9c154e02f273c6b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9C154E02F273C6B9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9c154e02f273c6b9(regime);
                    bencher.iter(|| reference_9c154e02f273c6b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B5EFCBD1FF407010.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b5efcbd1ff407010(regime);
                    bencher.iter(|| rust_b5efcbd1ff407010(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B5EFCBD1FF407010.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b5efcbd1ff407010(regime);
                    bencher.iter(|| reference_b5efcbd1ff407010(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F40B42AB2E1FC28B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f40b42ab2e1fc28b(regime);
                    bencher.iter(|| native_f40b42ab2e1fc28b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F40B42AB2E1FC28B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f40b42ab2e1fc28b(regime);
                    bencher.iter(|| rust_f40b42ab2e1fc28b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F40B42AB2E1FC28B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f40b42ab2e1fc28b(regime);
                    bencher.iter(|| reference_f40b42ab2e1fc28b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A622B30E398F6E37.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a622b30e398f6e37(regime);
                    bencher.iter(|| rust_a622b30e398f6e37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A622B30E398F6E37.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a622b30e398f6e37(regime);
                    bencher.iter(|| reference_a622b30e398f6e37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1CA719CF1533B69B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1ca719cf1533b69b(regime);
                    bencher.iter(|| native_1ca719cf1533b69b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1CA719CF1533B69B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1ca719cf1533b69b(regime);
                    bencher.iter(|| rust_1ca719cf1533b69b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1CA719CF1533B69B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1ca719cf1533b69b(regime);
                    bencher.iter(|| reference_1ca719cf1533b69b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF5C06D96D4AF222.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf5c06d96d4af222(regime);
                    bencher.iter(|| rust_cf5c06d96d4af222(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF5C06D96D4AF222.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf5c06d96d4af222(regime);
                    bencher.iter(|| reference_cf5c06d96d4af222(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F6F112B20C3CC877.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f6f112b20c3cc877(regime);
                    bencher.iter(|| native_f6f112b20c3cc877(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F6F112B20C3CC877.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f6f112b20c3cc877(regime);
                    bencher.iter(|| rust_f6f112b20c3cc877(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F6F112B20C3CC877.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f6f112b20c3cc877(regime);
                    bencher.iter(|| reference_f6f112b20c3cc877(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_293550CAEB0A7105.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_293550caeb0a7105(regime);
                    bencher.iter(|| native_293550caeb0a7105(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_293550CAEB0A7105.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_293550caeb0a7105(regime);
                    bencher.iter(|| rust_293550caeb0a7105(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_293550CAEB0A7105.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_293550caeb0a7105(regime);
                    bencher.iter(|| reference_293550caeb0a7105(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_77774A05C6A80051.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_77774a05c6a80051(regime);
                    bencher.iter(|| native_77774a05c6a80051(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_77774A05C6A80051.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_77774a05c6a80051(regime);
                    bencher.iter(|| rust_77774a05c6a80051(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_77774A05C6A80051.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_77774a05c6a80051(regime);
                    bencher.iter(|| reference_77774a05c6a80051(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_902D4F34234A8BF8 , REFERENCE_902D4F34234A8BF8 , NATIVE_A405E2593BD1398B , RUST_A405E2593BD1398B , REFERENCE_A405E2593BD1398B , RUST_E6706D2E43612B2D , REFERENCE_E6706D2E43612B2D , NATIVE_1A32C6C396790A49 , RUST_1A32C6C396790A49 , REFERENCE_1A32C6C396790A49 , NATIVE_6AB6D24611295E63 , RUST_6AB6D24611295E63 , REFERENCE_6AB6D24611295E63 , NATIVE_407A2DCC65FA26DA , RUST_407A2DCC65FA26DA , REFERENCE_407A2DCC65FA26DA , RUST_EB52B173DBB347C3 , REFERENCE_EB52B173DBB347C3 , RUST_653055C4A18AD677 , REFERENCE_653055C4A18AD677 , NATIVE_A57287B915ABA550 , RUST_A57287B915ABA550 , REFERENCE_A57287B915ABA550 , NATIVE_51F27176D22CD47C , RUST_51F27176D22CD47C , REFERENCE_51F27176D22CD47C , RUST_A1698EAEF38E38FD , REFERENCE_A1698EAEF38E38FD , RUST_0F800DA499DA190C , REFERENCE_0F800DA499DA190C , RUST_1993BE967767F33B , REFERENCE_1993BE967767F33B , RUST_1E115A40CB225B04 , REFERENCE_1E115A40CB225B04 , RUST_2CE90DD321C1F68E , REFERENCE_2CE90DD321C1F68E , NATIVE_306CDEEE9CA13C69 , RUST_306CDEEE9CA13C69 , REFERENCE_306CDEEE9CA13C69 , RUST_578873AFA80A839B , REFERENCE_578873AFA80A839B , NATIVE_6A6BE018D430AFF9 , RUST_6A6BE018D430AFF9 , REFERENCE_6A6BE018D430AFF9 , NATIVE_6CA219D4C6BD186F , RUST_6CA219D4C6BD186F , REFERENCE_6CA219D4C6BD186F , RUST_756F58FE68AE626B , REFERENCE_756F58FE68AE626B , RUST_9212F10F8AD3ADA6 , REFERENCE_9212F10F8AD3ADA6 , RUST_92BAAE43A161851A , REFERENCE_92BAAE43A161851A , NATIVE_9858B4CF3A178F6C , RUST_9858B4CF3A178F6C , REFERENCE_9858B4CF3A178F6C , RUST_9C154E02F273C6B9 , REFERENCE_9C154E02F273C6B9 , RUST_B5EFCBD1FF407010 , REFERENCE_B5EFCBD1FF407010 , NATIVE_F40B42AB2E1FC28B , RUST_F40B42AB2E1FC28B , REFERENCE_F40B42AB2E1FC28B , RUST_A622B30E398F6E37 , REFERENCE_A622B30E398F6E37 , NATIVE_1CA719CF1533B69B , RUST_1CA719CF1533B69B , REFERENCE_1CA719CF1533B69B , RUST_CF5C06D96D4AF222 , REFERENCE_CF5C06D96D4AF222 , NATIVE_F6F112B20C3CC877 , RUST_F6F112B20C3CC877 , REFERENCE_F6F112B20C3CC877 , NATIVE_293550CAEB0A7105 , RUST_293550CAEB0A7105 , REFERENCE_293550CAEB0A7105 , NATIVE_77774A05C6A80051 , RUST_77774A05C6A80051 , REFERENCE_77774A05C6A80051] , } , } ,);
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
