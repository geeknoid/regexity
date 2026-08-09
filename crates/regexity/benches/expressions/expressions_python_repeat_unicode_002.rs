//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_repeat_unicode_002";
regexity::regex!(Native0, "[A-Za-z][\\w$]*", dialect = Python);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "[A-Za-z][\\w$]*", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "[a-zA-Z][a-zA-Z\\d-]*", dialect = Python);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "[a-zA-Z][a-zA-Z\\d-]*", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "[A-Za-z_]\\w*", dialect = Python);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "[A-Za-z_]\\w*", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "[\\[\\(].*[\\]\\)]", dialect = Python);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "[\\[\\(].*[\\]\\)]", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "[#&]egg=([^&]*)", dialect = Python);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "[#&]egg=([^&]*)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "[#&]subdirectory=([^&]*)", dialect = Python);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "[#&]subdirectory=([^&]*)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, ".+?([\\w\\.]+)\\[(.+?)\\].+", dialect = Python);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, ".+?([\\w\\.]+)\\[(.+?)\\].+", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, ".+?[\\w\\.]+\\[.+?\\] (.+)", dialect = Python);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, ".+?[\\w\\.]+\\[.+?\\] (.+)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, ".+?\\] Received", dialect = Python);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, ".+?\\] Received", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, ".+?\\] Task", dialect = Python);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, ".+?\\] Task", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "[A-Za-z]+_\\d+", dialect = Python);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "[A-Za-z]+_\\d+", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\\s+(\\w+)", dialect = Python);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\s+(\\w+)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    ".+/([a-f0-9]{4}:[a-f0-9]{2}:[0|1][a-f0-9]\\.[0-7])/",
    dialect = Python
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    ".+/([a-f0-9]{4}:[a-f0-9]{2}:[0|1][a-f0-9]\\.[0-7])/",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "[^/]+\\.rst", dialect = Python);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "[^/]+\\.rst", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "[\\da-zA-Z]+://", dialect = Python);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "[\\da-zA-Z]+://", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\s+in\\s+", dialect = Python);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\s+in\\s+", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "\\w+[.]\\w+\\+?", dialect = Python);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "\\w+[.]\\w+\\+?", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "[^/\\\\]+-[^/\\\\]+\\.dist-info/",
    dialect = Python
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "[^/\\\\]+-[^/\\\\]+\\.dist-info/", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\d+\\.\\d+\\.\\d+", dialect = Python);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\d+\\.\\d+\\.\\d+", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\d+\\.\\d\\ds", dialect = Python);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\d+\\.\\d\\ds", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, " +size ([\\da-fx]+)", dialect = Python);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, " +size ([\\da-fx]+)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, " +segname ([\\S]+)", dialect = Python);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, " +segname ([\\S]+)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, " +filesize ([\\da-fx]+)", dialect = Python);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, " +filesize ([\\da-fx]+)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, " +sectname ([\\S]+)", dialect = Python);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, " +sectname ([\\S]+)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, ".*?(\\[(.*)\\])", dialect = Python);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, ".*?(\\[(.*)\\])", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, ".*?\n", dialect = Python);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, ".*?\n", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "[\\x09\\x20-\\x2F\\x3B-\\x40\\x5B-\\x60\\x7B-\\x7E]*(?P<token>[\\x00-\\x08\\x0A-\\x1F\\d:a-zA-Z\\x7F-\\xFF]+)",
    dialect = Python
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "[\\x09\\x20-\\x2F\\x3B-\\x40\\x5B-\\x60\\x7B-\\x7E]*(?P<token>[\\x00-\\x08\\x0A-\\x1F\\d:a-zA-Z\\x7F-\\xFF]+)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, ".*(Intel.*)", dialect = Python);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, ".*(Intel.*)", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, ".*(r|R)[\\\"'](-*)", dialect = Python);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, ".*(r|R)[\\\"'](-*)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "[\\s|\\[]*(\\w+)(?:\\s*=\\s*.*)",
    dialect = Python
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "[\\s|\\[]*(\\w+)(?:\\s*=\\s*.*)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\s*([+-]?)([0-9_]+)\\s*", dialect = Python);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\s*([+-]?)([0-9_]+)\\s*", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, ".*[*?\\[].*", dialect = Python);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, ".*[*?\\[].*", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 5595usize,
        id: "047f2787dc1c1ffa",
        pattern: "[A-Za-z][\\w$]*",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L2608",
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
        index: 6180usize,
        id: "49da61d5ad351efe",
        pattern: "[a-zA-Z][a-zA-Z\\d-]*",
        engine: "Python re",
        url: "https://github.com/pyca/cryptography/blob/78e0137ec874c69d5ec86560577b0283008dd1b8/src/cryptography/x509/name.py#L385",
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
        index: 5600usize,
        id: "6be75a1d8795f2a3",
        pattern: "[A-Za-z_]\\w*",
        engine: "Python re",
        url: "https://github.com/pandas-dev/pandas/blob/6eba694f5d8555717aea3acca35869537ba4856b/pandas/io/sql.py#L2801",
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
        index: 5637usize,
        id: "d82c319958262772",
        pattern: "[\\[\\(].*[\\]\\)]",
        engine: "Python re",
        url: "https://github.com/pandas-dev/pandas/blob/6eba694f5d8555717aea3acca35869537ba4856b/pandas/core/dtypes/dtypes.py#L2413",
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
        index: 5342usize,
        id: "a00789a0fdfa4c8b",
        pattern: "[#&]egg=([^&]*)",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_internal/models/link.py#L510",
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
        index: 5343usize,
        id: "e73d4a0704a5f5c3",
        pattern: "[#&]subdirectory=([^&]*)",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_internal/models/link.py#L530",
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
        index: 3536usize,
        id: "02a79c30dca84094",
        pattern: ".+?([\\w\\.]+)\\[(.+?)\\].+",
        engine: "Python re",
        url: "https://github.com/celery/celery/blob/8d2bccca0478cad48f31a75eaebc0ce389f65425/celery/bin/logtool.py#L15",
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
        index: 3539usize,
        id: "c0a3094c8ba22291",
        pattern: ".+?[\\w\\.]+\\[.+?\\] (.+)",
        engine: "Python re",
        url: "https://github.com/celery/celery/blob/8d2bccca0478cad48f31a75eaebc0ce389f65425/celery/bin/logtool.py#L16",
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
        index: 3540usize,
        id: "1123663f2868996b",
        pattern: ".+?\\] Received",
        engine: "Python re",
        url: "https://github.com/celery/celery/blob/8d2bccca0478cad48f31a75eaebc0ce389f65425/celery/bin/logtool.py#L13",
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
        index: 3541usize,
        id: "2cbe7c1a57bca625",
        pattern: ".+?\\] Task",
        engine: "Python re",
        url: "https://github.com/celery/celery/blob/8d2bccca0478cad48f31a75eaebc0ce389f65425/celery/bin/logtool.py#L14",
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
        index: 5592usize,
        id: "5918bf7fa705e874",
        pattern: "[A-Za-z]+_\\d+",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/models/big_bird/convert_bigbird_original_tf_checkpoint_to_pytorch.py#L135",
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
        index: 8304usize,
        id: "1845ce2a9be126f2",
        pattern: "\\s+(\\w+)",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/idlelib/colorizer.py#L72",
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
        index: 3529usize,
        id: "74a91a9f7fb1ab34",
        pattern: ".+/([a-f0-9]{4}:[a-f0-9]{2}:[0|1][a-f0-9]\\.[0-7])/",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/facts/hardware/linux.py#L840",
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
        index: 5902usize,
        id: "032aa67075793258",
        pattern: "[^/]+\\.rst",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/tools/format_docs_code.py#L35",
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
        index: 5677usize,
        id: "559e62cdc6aa022e",
        pattern: "[\\da-zA-Z]+://",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/downloader/external.py#L419",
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
        index: 8327usize,
        id: "41561aed486b1958",
        pattern: "\\s+in\\s+",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/_build_utils/tempita/_tempita.py#L42",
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
        index: 8390usize,
        id: "8c4e0a8dc3eb0783",
        pattern: "\\w+[.]\\w+\\+?",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/facts/system/distribution.py#L219",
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
        index: 5894usize,
        id: "c2851252848764c4",
        pattern: "[^/\\\\]+-[^/\\\\]+\\.dist-info/",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/pyproject_hooks/_in_process/_in_process.py#L219",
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
        index: 8032usize,
        id: "293e269e1d139d84",
        pattern: "\\d+\\.\\d+\\.\\d+",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/lib/_version.py#L55",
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
        index: 8034usize,
        id: "d5ca4e1ec222b36d",
        pattern: "\\d+\\.\\d\\ds",
        engine: "Python re",
        url: "https://github.com/pytest-dev/pytest/blob/6a30f9e5764d106ce5a37e5bb706e797d46e318f/src/_pytest/pytester.py#L513",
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
        index: 15423usize,
        id: "6657e317f0d32801",
        pattern: " +size ([\\da-fx]+)",
        engine: "Python re",
        url: "https://github.com/JWIMaster/Swift-5.10.1-for-iOS-6/blob/1f2dccbc1251c6e4d65c054d77b99666a5194de7/utils/cmpcodesize/cmpcodesize/compare.py#L112",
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
        index: 15422usize,
        id: "8b9cdafc6e15d835",
        pattern: " +segname ([\\S]+)",
        engine: "Python re",
        url: "https://github.com/JWIMaster/Swift-5.10.1-for-iOS-6/blob/1f2dccbc1251c6e4d65c054d77b99666a5194de7/utils/cmpcodesize/cmpcodesize/compare.py#L111",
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
        index: 15424usize,
        id: "b619b3f6c8602773",
        pattern: " +filesize ([\\da-fx]+)",
        engine: "Python re",
        url: "https://github.com/JWIMaster/Swift-5.10.1-for-iOS-6/blob/1f2dccbc1251c6e4d65c054d77b99666a5194de7/utils/cmpcodesize/cmpcodesize/compare.py#L113",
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
        index: 15421usize,
        id: "d69e057839221b77",
        pattern: " +sectname ([\\S]+)",
        engine: "Python re",
        url: "https://github.com/JWIMaster/Swift-5.10.1-for-iOS-6/blob/1f2dccbc1251c6e4d65c054d77b99666a5194de7/utils/cmpcodesize/cmpcodesize/compare.py#L110",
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
        index: 3450usize,
        id: "a66af0ad15546f8e",
        pattern: ".*?(\\[(.*)\\])",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/facts/hardware/linux.py#L824",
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
        index: 15499usize,
        id: "4f152fa670605010",
        pattern: ".*?\n",
        engine: "Python re",
        url: "https://github.com/zekriHichem/IloveFlask/blob/2cda9782244847ef5b4f8bbdb5eda66d35498b2f/venv/Lib/site-packages/pygments/lexers/shell.py#L25",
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
        index: 5822usize,
        id: "c44cd1a715c97f13",
        pattern: "[\\x09\\x20-\\x2F\\x3B-\\x40\\x5B-\\x60\\x7B-\\x7E]*(?P<token>[\\x00-\\x08\\x0A-\\x1F\\d:a-zA-Z\\x7F-\\xFF]+)",
        engine: "Python re",
        url: "https://github.com/aio-libs/aiohttp/blob/eb38b3cad06db0111bcfc637fae5bc6dfaa88ae9/aiohttp/cookiejar.py#L48",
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
        index: 3430usize,
        id: "586bfeda68338320",
        pattern: ".*(Intel.*)",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/facts/hardware/hpux.py#L71",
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
        index: 3434usize,
        id: "44b894ee3091ab29",
        pattern: ".*(r|R)[\\\"'](-*)",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/terminal/shortcuts/auto_match.py#L56",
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
        index: 5745usize,
        id: "70a7be7fceddf20d",
        pattern: "[\\s|\\[]*(\\w+)(?:\\s*=\\s*.*)",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/core/completer.py#L2123",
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
        index: 8200usize,
        id: "ed8c4d5357f9c704",
        pattern: "\\s*([+-]?)([0-9_]+)\\s*",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/_pylong.py#L405",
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
        index: 3473usize,
        id: "bb5b3c8da4488777",
        pattern: ".*[*?\\[].*",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/directives/other.py#L32",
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
    fn setup_native_047f2787dc1c1ffa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_047F2787DC1C1FFA,
        GROUP_NAME,
        "count_python_a_za_z_w_047f2787dc1c1ffa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_047f2787dc1c1ffa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_047f2787dc1c1ffa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_047f2787dc1c1ffa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_047f2787dc1c1ffa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_047f2787dc1c1ffa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_047f2787dc1c1ffa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_047f2787dc1c1ffa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_047f2787dc1c1ffa)]
    #[bench::space_run(args = (8usize), setup = setup_native_047f2787dc1c1ffa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_047f2787dc1c1ffa)]
    #[bench::alternating(args = (10usize), setup = setup_native_047f2787dc1c1ffa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_047f2787dc1c1ffa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_047f2787dc1c1ffa)]
    fn native_047f2787dc1c1ffa(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_047f2787dc1c1ffa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_047f2787dc1c1ffa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_047F2787DC1C1FFA,
        GROUP_NAME,
        "count_rust_a_za_z_w_047f2787dc1c1ffa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_047f2787dc1c1ffa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_047f2787dc1c1ffa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_047f2787dc1c1ffa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_047f2787dc1c1ffa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_047f2787dc1c1ffa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_047f2787dc1c1ffa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_047f2787dc1c1ffa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_047f2787dc1c1ffa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_047f2787dc1c1ffa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_047f2787dc1c1ffa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_047f2787dc1c1ffa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_047f2787dc1c1ffa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_047f2787dc1c1ffa)]
    fn rust_047f2787dc1c1ffa(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_047f2787dc1c1ffa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_047f2787dc1c1ffa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_047F2787DC1C1FFA,
        GROUP_NAME,
        "count_rust_a_za_z_w_047f2787dc1c1ffa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_047f2787dc1c1ffa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_047f2787dc1c1ffa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_047f2787dc1c1ffa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_047f2787dc1c1ffa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_047f2787dc1c1ffa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_047f2787dc1c1ffa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_047f2787dc1c1ffa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_047f2787dc1c1ffa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_047f2787dc1c1ffa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_047f2787dc1c1ffa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_047f2787dc1c1ffa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_047f2787dc1c1ffa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_047f2787dc1c1ffa)]
    fn reference_047f2787dc1c1ffa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_047f2787dc1c1ffa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_49da61d5ad351efe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_49DA61D5AD351EFE,
        GROUP_NAME,
        "count_rust_a_za_z_a_49da61d5ad351efe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_49da61d5ad351efe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_49da61d5ad351efe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_49da61d5ad351efe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_49da61d5ad351efe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_49da61d5ad351efe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_49da61d5ad351efe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_49da61d5ad351efe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_49da61d5ad351efe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_49da61d5ad351efe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_49da61d5ad351efe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_49da61d5ad351efe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_49da61d5ad351efe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_49da61d5ad351efe)]
    fn rust_49da61d5ad351efe(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_49da61d5ad351efe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_49da61d5ad351efe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_49DA61D5AD351EFE,
        GROUP_NAME,
        "count_rust_a_za_z_a_49da61d5ad351efe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_49da61d5ad351efe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_49da61d5ad351efe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_49da61d5ad351efe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_49da61d5ad351efe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_49da61d5ad351efe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_49da61d5ad351efe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_49da61d5ad351efe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_49da61d5ad351efe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_49da61d5ad351efe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_49da61d5ad351efe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_49da61d5ad351efe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_49da61d5ad351efe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_49da61d5ad351efe)]
    fn reference_49da61d5ad351efe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_49da61d5ad351efe"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6be75a1d8795f2a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6BE75A1D8795F2A3,
        GROUP_NAME,
        "count_python_a_za_z_w_6be75a1d8795f2a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6be75a1d8795f2a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6be75a1d8795f2a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6be75a1d8795f2a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6be75a1d8795f2a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6be75a1d8795f2a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6be75a1d8795f2a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6be75a1d8795f2a3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6be75a1d8795f2a3)]
    #[bench::space_run(args = (8usize), setup = setup_native_6be75a1d8795f2a3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6be75a1d8795f2a3)]
    #[bench::alternating(args = (10usize), setup = setup_native_6be75a1d8795f2a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6be75a1d8795f2a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6be75a1d8795f2a3)]
    fn native_6be75a1d8795f2a3(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6be75a1d8795f2a3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6be75a1d8795f2a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6BE75A1D8795F2A3,
        GROUP_NAME,
        "count_rust_a_za_z_w_6be75a1d8795f2a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6be75a1d8795f2a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6be75a1d8795f2a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6be75a1d8795f2a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6be75a1d8795f2a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6be75a1d8795f2a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6be75a1d8795f2a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6be75a1d8795f2a3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6be75a1d8795f2a3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6be75a1d8795f2a3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6be75a1d8795f2a3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6be75a1d8795f2a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6be75a1d8795f2a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6be75a1d8795f2a3)]
    fn rust_6be75a1d8795f2a3(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6be75a1d8795f2a3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6be75a1d8795f2a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6BE75A1D8795F2A3,
        GROUP_NAME,
        "count_rust_a_za_z_w_6be75a1d8795f2a3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6be75a1d8795f2a3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6be75a1d8795f2a3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6be75a1d8795f2a3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6be75a1d8795f2a3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6be75a1d8795f2a3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6be75a1d8795f2a3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6be75a1d8795f2a3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6be75a1d8795f2a3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6be75a1d8795f2a3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6be75a1d8795f2a3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6be75a1d8795f2a3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6be75a1d8795f2a3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6be75a1d8795f2a3)]
    fn reference_6be75a1d8795f2a3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6be75a1d8795f2a3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d82c319958262772(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D82C319958262772,
        GROUP_NAME,
        "count_rust_pattern_d82c319958262772"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d82c319958262772)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d82c319958262772)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d82c319958262772)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d82c319958262772)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d82c319958262772)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d82c319958262772)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d82c319958262772)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d82c319958262772)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d82c319958262772)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d82c319958262772)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d82c319958262772)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d82c319958262772)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d82c319958262772)]
    fn rust_d82c319958262772(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d82c319958262772"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d82c319958262772(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D82C319958262772,
        GROUP_NAME,
        "count_rust_pattern_d82c319958262772"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d82c319958262772)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d82c319958262772)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d82c319958262772)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d82c319958262772)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d82c319958262772)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d82c319958262772)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d82c319958262772)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d82c319958262772)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d82c319958262772)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d82c319958262772)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d82c319958262772)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d82c319958262772)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d82c319958262772)]
    fn reference_d82c319958262772(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d82c319958262772"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a00789a0fdfa4c8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A00789A0FDFA4C8B,
        GROUP_NAME,
        "count_python_egg_a00789a0fdfa4c8b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a00789a0fdfa4c8b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a00789a0fdfa4c8b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a00789a0fdfa4c8b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a00789a0fdfa4c8b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a00789a0fdfa4c8b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a00789a0fdfa4c8b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a00789a0fdfa4c8b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a00789a0fdfa4c8b)]
    #[bench::space_run(args = (8usize), setup = setup_native_a00789a0fdfa4c8b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a00789a0fdfa4c8b)]
    #[bench::alternating(args = (10usize), setup = setup_native_a00789a0fdfa4c8b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a00789a0fdfa4c8b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a00789a0fdfa4c8b)]
    fn native_a00789a0fdfa4c8b(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a00789a0fdfa4c8b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a00789a0fdfa4c8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A00789A0FDFA4C8B, GROUP_NAME, "count_rust_egg_a00789a0fdfa4c8b")]
    #[bench::empty(args = (0usize), setup = setup_rust_a00789a0fdfa4c8b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a00789a0fdfa4c8b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a00789a0fdfa4c8b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a00789a0fdfa4c8b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a00789a0fdfa4c8b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a00789a0fdfa4c8b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a00789a0fdfa4c8b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a00789a0fdfa4c8b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a00789a0fdfa4c8b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a00789a0fdfa4c8b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a00789a0fdfa4c8b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a00789a0fdfa4c8b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a00789a0fdfa4c8b)]
    fn rust_a00789a0fdfa4c8b(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a00789a0fdfa4c8b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a00789a0fdfa4c8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A00789A0FDFA4C8B,
        GROUP_NAME,
        "count_rust_egg_a00789a0fdfa4c8b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a00789a0fdfa4c8b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a00789a0fdfa4c8b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a00789a0fdfa4c8b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a00789a0fdfa4c8b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a00789a0fdfa4c8b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a00789a0fdfa4c8b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a00789a0fdfa4c8b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a00789a0fdfa4c8b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a00789a0fdfa4c8b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a00789a0fdfa4c8b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a00789a0fdfa4c8b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a00789a0fdfa4c8b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a00789a0fdfa4c8b)]
    fn reference_a00789a0fdfa4c8b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a00789a0fdfa4c8b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e73d4a0704a5f5c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E73D4A0704A5F5C3,
        GROUP_NAME,
        "count_python_subdirectory_e73d4a0704a5f5c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e73d4a0704a5f5c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e73d4a0704a5f5c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e73d4a0704a5f5c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e73d4a0704a5f5c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e73d4a0704a5f5c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e73d4a0704a5f5c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e73d4a0704a5f5c3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e73d4a0704a5f5c3)]
    #[bench::space_run(args = (8usize), setup = setup_native_e73d4a0704a5f5c3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e73d4a0704a5f5c3)]
    #[bench::alternating(args = (10usize), setup = setup_native_e73d4a0704a5f5c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e73d4a0704a5f5c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e73d4a0704a5f5c3)]
    fn native_e73d4a0704a5f5c3(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e73d4a0704a5f5c3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e73d4a0704a5f5c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E73D4A0704A5F5C3,
        GROUP_NAME,
        "count_rust_subdirectory_e73d4a0704a5f5c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e73d4a0704a5f5c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e73d4a0704a5f5c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e73d4a0704a5f5c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e73d4a0704a5f5c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e73d4a0704a5f5c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e73d4a0704a5f5c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e73d4a0704a5f5c3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e73d4a0704a5f5c3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e73d4a0704a5f5c3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e73d4a0704a5f5c3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e73d4a0704a5f5c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e73d4a0704a5f5c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e73d4a0704a5f5c3)]
    fn rust_e73d4a0704a5f5c3(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e73d4a0704a5f5c3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e73d4a0704a5f5c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E73D4A0704A5F5C3,
        GROUP_NAME,
        "count_rust_subdirectory_e73d4a0704a5f5c3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e73d4a0704a5f5c3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e73d4a0704a5f5c3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e73d4a0704a5f5c3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e73d4a0704a5f5c3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e73d4a0704a5f5c3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e73d4a0704a5f5c3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e73d4a0704a5f5c3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e73d4a0704a5f5c3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e73d4a0704a5f5c3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e73d4a0704a5f5c3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e73d4a0704a5f5c3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e73d4a0704a5f5c3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e73d4a0704a5f5c3)]
    fn reference_e73d4a0704a5f5c3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e73d4a0704a5f5c3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_02a79c30dca84094(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_02A79C30DCA84094, GROUP_NAME, "count_python_w_02a79c30dca84094")]
    #[bench::empty(args = (0usize), setup = setup_native_02a79c30dca84094)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_02a79c30dca84094)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_02a79c30dca84094)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_02a79c30dca84094)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_02a79c30dca84094)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_02a79c30dca84094)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_02a79c30dca84094)]
    #[bench::zero_run(args = (7usize), setup = setup_native_02a79c30dca84094)]
    #[bench::space_run(args = (8usize), setup = setup_native_02a79c30dca84094)]
    #[bench::newline_run(args = (9usize), setup = setup_native_02a79c30dca84094)]
    #[bench::alternating(args = (10usize), setup = setup_native_02a79c30dca84094)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_02a79c30dca84094)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_02a79c30dca84094)]
    fn native_02a79c30dca84094(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_02a79c30dca84094"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_02a79c30dca84094(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_02A79C30DCA84094, GROUP_NAME, "count_rust_w_02a79c30dca84094")]
    #[bench::empty(args = (0usize), setup = setup_rust_02a79c30dca84094)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_02a79c30dca84094)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_02a79c30dca84094)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_02a79c30dca84094)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_02a79c30dca84094)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_02a79c30dca84094)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_02a79c30dca84094)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_02a79c30dca84094)]
    #[bench::space_run(args = (8usize), setup = setup_rust_02a79c30dca84094)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_02a79c30dca84094)]
    #[bench::alternating(args = (10usize), setup = setup_rust_02a79c30dca84094)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_02a79c30dca84094)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_02a79c30dca84094)]
    fn rust_02a79c30dca84094(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_02a79c30dca84094"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_02a79c30dca84094(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_02A79C30DCA84094,
        GROUP_NAME,
        "count_rust_w_02a79c30dca84094"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_02a79c30dca84094)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_02a79c30dca84094)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_02a79c30dca84094)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_02a79c30dca84094)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_02a79c30dca84094)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_02a79c30dca84094)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_02a79c30dca84094)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_02a79c30dca84094)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_02a79c30dca84094)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_02a79c30dca84094)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_02a79c30dca84094)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_02a79c30dca84094)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_02a79c30dca84094)]
    fn reference_02a79c30dca84094(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_02a79c30dca84094"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c0a3094c8ba22291(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_C0A3094C8BA22291, GROUP_NAME, "count_python_w_c0a3094c8ba22291")]
    #[bench::empty(args = (0usize), setup = setup_native_c0a3094c8ba22291)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c0a3094c8ba22291)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c0a3094c8ba22291)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c0a3094c8ba22291)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c0a3094c8ba22291)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c0a3094c8ba22291)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c0a3094c8ba22291)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c0a3094c8ba22291)]
    #[bench::space_run(args = (8usize), setup = setup_native_c0a3094c8ba22291)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c0a3094c8ba22291)]
    #[bench::alternating(args = (10usize), setup = setup_native_c0a3094c8ba22291)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c0a3094c8ba22291)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c0a3094c8ba22291)]
    fn native_c0a3094c8ba22291(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c0a3094c8ba22291"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c0a3094c8ba22291(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C0A3094C8BA22291, GROUP_NAME, "count_rust_w_c0a3094c8ba22291")]
    #[bench::empty(args = (0usize), setup = setup_rust_c0a3094c8ba22291)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c0a3094c8ba22291)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c0a3094c8ba22291)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c0a3094c8ba22291)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c0a3094c8ba22291)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c0a3094c8ba22291)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c0a3094c8ba22291)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c0a3094c8ba22291)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c0a3094c8ba22291)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c0a3094c8ba22291)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c0a3094c8ba22291)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c0a3094c8ba22291)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c0a3094c8ba22291)]
    fn rust_c0a3094c8ba22291(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c0a3094c8ba22291"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c0a3094c8ba22291(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C0A3094C8BA22291,
        GROUP_NAME,
        "count_rust_w_c0a3094c8ba22291"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c0a3094c8ba22291)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c0a3094c8ba22291)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c0a3094c8ba22291)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c0a3094c8ba22291)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c0a3094c8ba22291)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c0a3094c8ba22291)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c0a3094c8ba22291)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c0a3094c8ba22291)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c0a3094c8ba22291)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c0a3094c8ba22291)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c0a3094c8ba22291)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c0a3094c8ba22291)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c0a3094c8ba22291)]
    fn reference_c0a3094c8ba22291(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c0a3094c8ba22291"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1123663f2868996b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1123663F2868996B,
        GROUP_NAME,
        "count_rust_received_1123663f2868996b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1123663f2868996b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1123663f2868996b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1123663f2868996b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1123663f2868996b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1123663f2868996b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1123663f2868996b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1123663f2868996b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1123663f2868996b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1123663f2868996b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1123663f2868996b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1123663f2868996b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1123663f2868996b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1123663f2868996b)]
    fn rust_1123663f2868996b(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1123663f2868996b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1123663f2868996b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1123663F2868996B,
        GROUP_NAME,
        "count_rust_received_1123663f2868996b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1123663f2868996b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1123663f2868996b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1123663f2868996b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1123663f2868996b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1123663f2868996b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1123663f2868996b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1123663f2868996b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1123663f2868996b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1123663f2868996b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1123663f2868996b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1123663f2868996b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1123663f2868996b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1123663f2868996b)]
    fn reference_1123663f2868996b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1123663f2868996b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2cbe7c1a57bca625(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2CBE7C1A57BCA625, GROUP_NAME, "count_rust_task_2cbe7c1a57bca625")]
    #[bench::empty(args = (0usize), setup = setup_rust_2cbe7c1a57bca625)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2cbe7c1a57bca625)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2cbe7c1a57bca625)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2cbe7c1a57bca625)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2cbe7c1a57bca625)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2cbe7c1a57bca625)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2cbe7c1a57bca625)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2cbe7c1a57bca625)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2cbe7c1a57bca625)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2cbe7c1a57bca625)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2cbe7c1a57bca625)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2cbe7c1a57bca625)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2cbe7c1a57bca625)]
    fn rust_2cbe7c1a57bca625(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2cbe7c1a57bca625"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2cbe7c1a57bca625(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2CBE7C1A57BCA625,
        GROUP_NAME,
        "count_rust_task_2cbe7c1a57bca625"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2cbe7c1a57bca625)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2cbe7c1a57bca625)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2cbe7c1a57bca625)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2cbe7c1a57bca625)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2cbe7c1a57bca625)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2cbe7c1a57bca625)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2cbe7c1a57bca625)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2cbe7c1a57bca625)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2cbe7c1a57bca625)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2cbe7c1a57bca625)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2cbe7c1a57bca625)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2cbe7c1a57bca625)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2cbe7c1a57bca625)]
    fn reference_2cbe7c1a57bca625(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2cbe7c1a57bca625"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5918bf7fa705e874(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5918BF7FA705E874,
        GROUP_NAME,
        "count_rust_a_za_z_d_5918bf7fa705e874"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5918bf7fa705e874)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5918bf7fa705e874)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5918bf7fa705e874)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5918bf7fa705e874)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5918bf7fa705e874)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5918bf7fa705e874)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5918bf7fa705e874)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5918bf7fa705e874)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5918bf7fa705e874)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5918bf7fa705e874)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5918bf7fa705e874)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5918bf7fa705e874)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5918bf7fa705e874)]
    fn rust_5918bf7fa705e874(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5918bf7fa705e874"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5918bf7fa705e874(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5918BF7FA705E874,
        GROUP_NAME,
        "count_rust_a_za_z_d_5918bf7fa705e874"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5918bf7fa705e874)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5918bf7fa705e874)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5918bf7fa705e874)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5918bf7fa705e874)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5918bf7fa705e874)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5918bf7fa705e874)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5918bf7fa705e874)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5918bf7fa705e874)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5918bf7fa705e874)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5918bf7fa705e874)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5918bf7fa705e874)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5918bf7fa705e874)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5918bf7fa705e874)]
    fn reference_5918bf7fa705e874(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5918bf7fa705e874"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1845ce2a9be126f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1845CE2A9BE126F2,
        GROUP_NAME,
        "count_python_s_w_1845ce2a9be126f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1845ce2a9be126f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1845ce2a9be126f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1845ce2a9be126f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1845ce2a9be126f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1845ce2a9be126f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1845ce2a9be126f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1845ce2a9be126f2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1845ce2a9be126f2)]
    #[bench::space_run(args = (8usize), setup = setup_native_1845ce2a9be126f2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1845ce2a9be126f2)]
    #[bench::alternating(args = (10usize), setup = setup_native_1845ce2a9be126f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1845ce2a9be126f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1845ce2a9be126f2)]
    fn native_1845ce2a9be126f2(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1845ce2a9be126f2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1845ce2a9be126f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1845CE2A9BE126F2, GROUP_NAME, "count_rust_s_w_1845ce2a9be126f2")]
    #[bench::empty(args = (0usize), setup = setup_rust_1845ce2a9be126f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1845ce2a9be126f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1845ce2a9be126f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1845ce2a9be126f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1845ce2a9be126f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1845ce2a9be126f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1845ce2a9be126f2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1845ce2a9be126f2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1845ce2a9be126f2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1845ce2a9be126f2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1845ce2a9be126f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1845ce2a9be126f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1845ce2a9be126f2)]
    fn rust_1845ce2a9be126f2(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1845ce2a9be126f2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1845ce2a9be126f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1845CE2A9BE126F2,
        GROUP_NAME,
        "count_rust_s_w_1845ce2a9be126f2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1845ce2a9be126f2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1845ce2a9be126f2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1845ce2a9be126f2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1845ce2a9be126f2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1845ce2a9be126f2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1845ce2a9be126f2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1845ce2a9be126f2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1845ce2a9be126f2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1845ce2a9be126f2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1845ce2a9be126f2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1845ce2a9be126f2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1845ce2a9be126f2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1845ce2a9be126f2)]
    fn reference_1845ce2a9be126f2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1845ce2a9be126f2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_74a91a9f7fb1ab34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_74A91A9F7FB1AB34,
        GROUP_NAME,
        "count_python_a_f0_9_4_74a91a9f7fb1ab34"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_74a91a9f7fb1ab34)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_74a91a9f7fb1ab34)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_74a91a9f7fb1ab34)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_74a91a9f7fb1ab34)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_74a91a9f7fb1ab34)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_74a91a9f7fb1ab34)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_74a91a9f7fb1ab34)]
    #[bench::zero_run(args = (7usize), setup = setup_native_74a91a9f7fb1ab34)]
    #[bench::space_run(args = (8usize), setup = setup_native_74a91a9f7fb1ab34)]
    #[bench::newline_run(args = (9usize), setup = setup_native_74a91a9f7fb1ab34)]
    #[bench::alternating(args = (10usize), setup = setup_native_74a91a9f7fb1ab34)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_74a91a9f7fb1ab34)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_74a91a9f7fb1ab34)]
    fn native_74a91a9f7fb1ab34(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_74a91a9f7fb1ab34"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_74a91a9f7fb1ab34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_74A91A9F7FB1AB34,
        GROUP_NAME,
        "count_rust_a_f0_9_4_74a91a9f7fb1ab34"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_74a91a9f7fb1ab34)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_74a91a9f7fb1ab34)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_74a91a9f7fb1ab34)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_74a91a9f7fb1ab34)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_74a91a9f7fb1ab34)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_74a91a9f7fb1ab34)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_74a91a9f7fb1ab34)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_74a91a9f7fb1ab34)]
    #[bench::space_run(args = (8usize), setup = setup_rust_74a91a9f7fb1ab34)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_74a91a9f7fb1ab34)]
    #[bench::alternating(args = (10usize), setup = setup_rust_74a91a9f7fb1ab34)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_74a91a9f7fb1ab34)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_74a91a9f7fb1ab34)]
    fn rust_74a91a9f7fb1ab34(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_74a91a9f7fb1ab34"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_74a91a9f7fb1ab34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_74A91A9F7FB1AB34,
        GROUP_NAME,
        "count_rust_a_f0_9_4_74a91a9f7fb1ab34"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_74a91a9f7fb1ab34)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_74a91a9f7fb1ab34)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_74a91a9f7fb1ab34)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_74a91a9f7fb1ab34)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_74a91a9f7fb1ab34)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_74a91a9f7fb1ab34)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_74a91a9f7fb1ab34)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_74a91a9f7fb1ab34)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_74a91a9f7fb1ab34)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_74a91a9f7fb1ab34)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_74a91a9f7fb1ab34)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_74a91a9f7fb1ab34)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_74a91a9f7fb1ab34)]
    fn reference_74a91a9f7fb1ab34(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_74a91a9f7fb1ab34"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_032aa67075793258(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_032AA67075793258, GROUP_NAME, "count_rust_rst_032aa67075793258")]
    #[bench::empty(args = (0usize), setup = setup_rust_032aa67075793258)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_032aa67075793258)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_032aa67075793258)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_032aa67075793258)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_032aa67075793258)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_032aa67075793258)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_032aa67075793258)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_032aa67075793258)]
    #[bench::space_run(args = (8usize), setup = setup_rust_032aa67075793258)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_032aa67075793258)]
    #[bench::alternating(args = (10usize), setup = setup_rust_032aa67075793258)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_032aa67075793258)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_032aa67075793258)]
    fn rust_032aa67075793258(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_032aa67075793258"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_032aa67075793258(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_032AA67075793258,
        GROUP_NAME,
        "count_rust_rst_032aa67075793258"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_032aa67075793258)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_032aa67075793258)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_032aa67075793258)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_032aa67075793258)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_032aa67075793258)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_032aa67075793258)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_032aa67075793258)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_032aa67075793258)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_032aa67075793258)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_032aa67075793258)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_032aa67075793258)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_032aa67075793258)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_032aa67075793258)]
    fn reference_032aa67075793258(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_032aa67075793258"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_559e62cdc6aa022e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_559E62CDC6AA022E,
        GROUP_NAME,
        "count_rust_da_za_z_559e62cdc6aa022e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_559e62cdc6aa022e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_559e62cdc6aa022e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_559e62cdc6aa022e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_559e62cdc6aa022e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_559e62cdc6aa022e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_559e62cdc6aa022e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_559e62cdc6aa022e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_559e62cdc6aa022e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_559e62cdc6aa022e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_559e62cdc6aa022e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_559e62cdc6aa022e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_559e62cdc6aa022e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_559e62cdc6aa022e)]
    fn rust_559e62cdc6aa022e(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_559e62cdc6aa022e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_559e62cdc6aa022e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_559E62CDC6AA022E,
        GROUP_NAME,
        "count_rust_da_za_z_559e62cdc6aa022e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_559e62cdc6aa022e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_559e62cdc6aa022e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_559e62cdc6aa022e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_559e62cdc6aa022e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_559e62cdc6aa022e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_559e62cdc6aa022e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_559e62cdc6aa022e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_559e62cdc6aa022e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_559e62cdc6aa022e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_559e62cdc6aa022e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_559e62cdc6aa022e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_559e62cdc6aa022e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_559e62cdc6aa022e)]
    fn reference_559e62cdc6aa022e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_559e62cdc6aa022e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_41561aed486b1958(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_41561AED486B1958,
        GROUP_NAME,
        "count_python_s_in_s_41561aed486b1958"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_41561aed486b1958)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_41561aed486b1958)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_41561aed486b1958)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_41561aed486b1958)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_41561aed486b1958)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_41561aed486b1958)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_41561aed486b1958)]
    #[bench::zero_run(args = (7usize), setup = setup_native_41561aed486b1958)]
    #[bench::space_run(args = (8usize), setup = setup_native_41561aed486b1958)]
    #[bench::newline_run(args = (9usize), setup = setup_native_41561aed486b1958)]
    #[bench::alternating(args = (10usize), setup = setup_native_41561aed486b1958)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_41561aed486b1958)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_41561aed486b1958)]
    fn native_41561aed486b1958(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_41561aed486b1958"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_41561aed486b1958(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_41561AED486B1958,
        GROUP_NAME,
        "count_rust_s_in_s_41561aed486b1958"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_41561aed486b1958)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_41561aed486b1958)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_41561aed486b1958)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_41561aed486b1958)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_41561aed486b1958)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_41561aed486b1958)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_41561aed486b1958)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_41561aed486b1958)]
    #[bench::space_run(args = (8usize), setup = setup_rust_41561aed486b1958)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_41561aed486b1958)]
    #[bench::alternating(args = (10usize), setup = setup_rust_41561aed486b1958)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_41561aed486b1958)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_41561aed486b1958)]
    fn rust_41561aed486b1958(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_41561aed486b1958"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_41561aed486b1958(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_41561AED486B1958,
        GROUP_NAME,
        "count_rust_s_in_s_41561aed486b1958"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_41561aed486b1958)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_41561aed486b1958)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_41561aed486b1958)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_41561aed486b1958)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_41561aed486b1958)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_41561aed486b1958)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_41561aed486b1958)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_41561aed486b1958)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_41561aed486b1958)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_41561aed486b1958)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_41561aed486b1958)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_41561aed486b1958)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_41561aed486b1958)]
    fn reference_41561aed486b1958(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_41561aed486b1958"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8c4e0a8dc3eb0783(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8C4E0A8DC3EB0783,
        GROUP_NAME,
        "count_python_w_w_8c4e0a8dc3eb0783"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8c4e0a8dc3eb0783)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8c4e0a8dc3eb0783)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8c4e0a8dc3eb0783)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8c4e0a8dc3eb0783)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8c4e0a8dc3eb0783)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8c4e0a8dc3eb0783)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8c4e0a8dc3eb0783)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8c4e0a8dc3eb0783)]
    #[bench::space_run(args = (8usize), setup = setup_native_8c4e0a8dc3eb0783)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8c4e0a8dc3eb0783)]
    #[bench::alternating(args = (10usize), setup = setup_native_8c4e0a8dc3eb0783)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8c4e0a8dc3eb0783)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8c4e0a8dc3eb0783)]
    fn native_8c4e0a8dc3eb0783(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8c4e0a8dc3eb0783"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8c4e0a8dc3eb0783(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8C4E0A8DC3EB0783, GROUP_NAME, "count_rust_w_w_8c4e0a8dc3eb0783")]
    #[bench::empty(args = (0usize), setup = setup_rust_8c4e0a8dc3eb0783)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8c4e0a8dc3eb0783)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8c4e0a8dc3eb0783)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8c4e0a8dc3eb0783)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8c4e0a8dc3eb0783)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8c4e0a8dc3eb0783)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8c4e0a8dc3eb0783)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8c4e0a8dc3eb0783)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8c4e0a8dc3eb0783)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8c4e0a8dc3eb0783)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8c4e0a8dc3eb0783)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8c4e0a8dc3eb0783)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8c4e0a8dc3eb0783)]
    fn rust_8c4e0a8dc3eb0783(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8c4e0a8dc3eb0783"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8c4e0a8dc3eb0783(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8C4E0A8DC3EB0783,
        GROUP_NAME,
        "count_rust_w_w_8c4e0a8dc3eb0783"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8c4e0a8dc3eb0783)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8c4e0a8dc3eb0783)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8c4e0a8dc3eb0783)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8c4e0a8dc3eb0783)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8c4e0a8dc3eb0783)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8c4e0a8dc3eb0783)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8c4e0a8dc3eb0783)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8c4e0a8dc3eb0783)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8c4e0a8dc3eb0783)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8c4e0a8dc3eb0783)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8c4e0a8dc3eb0783)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8c4e0a8dc3eb0783)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8c4e0a8dc3eb0783)]
    fn reference_8c4e0a8dc3eb0783(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8c4e0a8dc3eb0783"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c2851252848764c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C2851252848764C4,
        GROUP_NAME,
        "count_rust_dist_info_c2851252848764c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c2851252848764c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c2851252848764c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c2851252848764c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c2851252848764c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c2851252848764c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c2851252848764c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c2851252848764c4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c2851252848764c4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c2851252848764c4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c2851252848764c4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c2851252848764c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c2851252848764c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c2851252848764c4)]
    fn rust_c2851252848764c4(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c2851252848764c4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c2851252848764c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C2851252848764C4,
        GROUP_NAME,
        "count_rust_dist_info_c2851252848764c4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c2851252848764c4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c2851252848764c4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c2851252848764c4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c2851252848764c4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c2851252848764c4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c2851252848764c4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c2851252848764c4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c2851252848764c4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c2851252848764c4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c2851252848764c4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c2851252848764c4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c2851252848764c4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c2851252848764c4)]
    fn reference_c2851252848764c4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c2851252848764c4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_293e269e1d139d84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_293E269E1D139D84, GROUP_NAME, "count_rust_d_d_d_293e269e1d139d84")]
    #[bench::empty(args = (0usize), setup = setup_rust_293e269e1d139d84)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_293e269e1d139d84)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_293e269e1d139d84)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_293e269e1d139d84)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_293e269e1d139d84)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_293e269e1d139d84)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_293e269e1d139d84)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_293e269e1d139d84)]
    #[bench::space_run(args = (8usize), setup = setup_rust_293e269e1d139d84)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_293e269e1d139d84)]
    #[bench::alternating(args = (10usize), setup = setup_rust_293e269e1d139d84)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_293e269e1d139d84)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_293e269e1d139d84)]
    fn rust_293e269e1d139d84(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_293e269e1d139d84"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_293e269e1d139d84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_293E269E1D139D84,
        GROUP_NAME,
        "count_rust_d_d_d_293e269e1d139d84"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_293e269e1d139d84)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_293e269e1d139d84)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_293e269e1d139d84)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_293e269e1d139d84)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_293e269e1d139d84)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_293e269e1d139d84)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_293e269e1d139d84)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_293e269e1d139d84)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_293e269e1d139d84)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_293e269e1d139d84)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_293e269e1d139d84)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_293e269e1d139d84)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_293e269e1d139d84)]
    fn reference_293e269e1d139d84(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_293e269e1d139d84"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d5ca4e1ec222b36d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D5CA4E1EC222B36D,
        GROUP_NAME,
        "count_rust_d_d_ds_d5ca4e1ec222b36d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d5ca4e1ec222b36d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d5ca4e1ec222b36d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d5ca4e1ec222b36d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d5ca4e1ec222b36d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d5ca4e1ec222b36d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d5ca4e1ec222b36d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d5ca4e1ec222b36d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d5ca4e1ec222b36d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d5ca4e1ec222b36d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d5ca4e1ec222b36d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d5ca4e1ec222b36d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d5ca4e1ec222b36d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d5ca4e1ec222b36d)]
    fn rust_d5ca4e1ec222b36d(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d5ca4e1ec222b36d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d5ca4e1ec222b36d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D5CA4E1EC222B36D,
        GROUP_NAME,
        "count_rust_d_d_ds_d5ca4e1ec222b36d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d5ca4e1ec222b36d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d5ca4e1ec222b36d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d5ca4e1ec222b36d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d5ca4e1ec222b36d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d5ca4e1ec222b36d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d5ca4e1ec222b36d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d5ca4e1ec222b36d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d5ca4e1ec222b36d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d5ca4e1ec222b36d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d5ca4e1ec222b36d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d5ca4e1ec222b36d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d5ca4e1ec222b36d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d5ca4e1ec222b36d)]
    fn reference_d5ca4e1ec222b36d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d5ca4e1ec222b36d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6657e317f0d32801(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6657E317F0D32801,
        GROUP_NAME,
        "count_python_size_da_fx_6657e317f0d32801"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6657e317f0d32801)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6657e317f0d32801)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6657e317f0d32801)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6657e317f0d32801)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6657e317f0d32801)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6657e317f0d32801)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6657e317f0d32801)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6657e317f0d32801)]
    #[bench::space_run(args = (8usize), setup = setup_native_6657e317f0d32801)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6657e317f0d32801)]
    #[bench::alternating(args = (10usize), setup = setup_native_6657e317f0d32801)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6657e317f0d32801)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6657e317f0d32801)]
    fn native_6657e317f0d32801(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6657e317f0d32801"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6657e317f0d32801(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6657E317F0D32801,
        GROUP_NAME,
        "count_rust_size_da_fx_6657e317f0d32801"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6657e317f0d32801)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6657e317f0d32801)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6657e317f0d32801)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6657e317f0d32801)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6657e317f0d32801)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6657e317f0d32801)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6657e317f0d32801)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6657e317f0d32801)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6657e317f0d32801)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6657e317f0d32801)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6657e317f0d32801)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6657e317f0d32801)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6657e317f0d32801)]
    fn rust_6657e317f0d32801(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6657e317f0d32801"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6657e317f0d32801(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6657E317F0D32801,
        GROUP_NAME,
        "count_rust_size_da_fx_6657e317f0d32801"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6657e317f0d32801)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6657e317f0d32801)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6657e317f0d32801)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6657e317f0d32801)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6657e317f0d32801)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6657e317f0d32801)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6657e317f0d32801)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6657e317f0d32801)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6657e317f0d32801)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6657e317f0d32801)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6657e317f0d32801)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6657e317f0d32801)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6657e317f0d32801)]
    fn reference_6657e317f0d32801(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6657e317f0d32801"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8b9cdafc6e15d835(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8B9CDAFC6E15D835,
        GROUP_NAME,
        "count_python_segname_s_8b9cdafc6e15d835"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8b9cdafc6e15d835)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8b9cdafc6e15d835)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8b9cdafc6e15d835)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8b9cdafc6e15d835)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8b9cdafc6e15d835)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8b9cdafc6e15d835)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8b9cdafc6e15d835)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8b9cdafc6e15d835)]
    #[bench::space_run(args = (8usize), setup = setup_native_8b9cdafc6e15d835)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8b9cdafc6e15d835)]
    #[bench::alternating(args = (10usize), setup = setup_native_8b9cdafc6e15d835)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8b9cdafc6e15d835)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8b9cdafc6e15d835)]
    fn native_8b9cdafc6e15d835(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8b9cdafc6e15d835"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8b9cdafc6e15d835(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8B9CDAFC6E15D835,
        GROUP_NAME,
        "count_rust_segname_s_8b9cdafc6e15d835"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8b9cdafc6e15d835)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8b9cdafc6e15d835)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8b9cdafc6e15d835)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8b9cdafc6e15d835)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8b9cdafc6e15d835)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8b9cdafc6e15d835)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8b9cdafc6e15d835)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8b9cdafc6e15d835)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8b9cdafc6e15d835)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8b9cdafc6e15d835)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8b9cdafc6e15d835)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8b9cdafc6e15d835)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8b9cdafc6e15d835)]
    fn rust_8b9cdafc6e15d835(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8b9cdafc6e15d835"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8b9cdafc6e15d835(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8B9CDAFC6E15D835,
        GROUP_NAME,
        "count_rust_segname_s_8b9cdafc6e15d835"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8b9cdafc6e15d835)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8b9cdafc6e15d835)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8b9cdafc6e15d835)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8b9cdafc6e15d835)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8b9cdafc6e15d835)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8b9cdafc6e15d835)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8b9cdafc6e15d835)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8b9cdafc6e15d835)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8b9cdafc6e15d835)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8b9cdafc6e15d835)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8b9cdafc6e15d835)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8b9cdafc6e15d835)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8b9cdafc6e15d835)]
    fn reference_8b9cdafc6e15d835(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8b9cdafc6e15d835"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b619b3f6c8602773(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B619B3F6C8602773,
        GROUP_NAME,
        "count_python_filesize_da_fx_b619b3f6c8602773"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b619b3f6c8602773)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b619b3f6c8602773)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b619b3f6c8602773)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b619b3f6c8602773)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b619b3f6c8602773)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b619b3f6c8602773)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b619b3f6c8602773)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b619b3f6c8602773)]
    #[bench::space_run(args = (8usize), setup = setup_native_b619b3f6c8602773)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b619b3f6c8602773)]
    #[bench::alternating(args = (10usize), setup = setup_native_b619b3f6c8602773)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b619b3f6c8602773)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b619b3f6c8602773)]
    fn native_b619b3f6c8602773(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b619b3f6c8602773"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b619b3f6c8602773(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B619B3F6C8602773,
        GROUP_NAME,
        "count_rust_filesize_da_fx_b619b3f6c8602773"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b619b3f6c8602773)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b619b3f6c8602773)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b619b3f6c8602773)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b619b3f6c8602773)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b619b3f6c8602773)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b619b3f6c8602773)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b619b3f6c8602773)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b619b3f6c8602773)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b619b3f6c8602773)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b619b3f6c8602773)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b619b3f6c8602773)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b619b3f6c8602773)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b619b3f6c8602773)]
    fn rust_b619b3f6c8602773(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b619b3f6c8602773"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b619b3f6c8602773(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B619B3F6C8602773,
        GROUP_NAME,
        "count_rust_filesize_da_fx_b619b3f6c8602773"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b619b3f6c8602773)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b619b3f6c8602773)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b619b3f6c8602773)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b619b3f6c8602773)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b619b3f6c8602773)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b619b3f6c8602773)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b619b3f6c8602773)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b619b3f6c8602773)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b619b3f6c8602773)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b619b3f6c8602773)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b619b3f6c8602773)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b619b3f6c8602773)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b619b3f6c8602773)]
    fn reference_b619b3f6c8602773(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b619b3f6c8602773"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d69e057839221b77(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D69E057839221B77,
        GROUP_NAME,
        "count_python_sectname_s_d69e057839221b77"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d69e057839221b77)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d69e057839221b77)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d69e057839221b77)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d69e057839221b77)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d69e057839221b77)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d69e057839221b77)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d69e057839221b77)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d69e057839221b77)]
    #[bench::space_run(args = (8usize), setup = setup_native_d69e057839221b77)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d69e057839221b77)]
    #[bench::alternating(args = (10usize), setup = setup_native_d69e057839221b77)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d69e057839221b77)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d69e057839221b77)]
    fn native_d69e057839221b77(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d69e057839221b77"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d69e057839221b77(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D69E057839221B77,
        GROUP_NAME,
        "count_rust_sectname_s_d69e057839221b77"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d69e057839221b77)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d69e057839221b77)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d69e057839221b77)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d69e057839221b77)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d69e057839221b77)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d69e057839221b77)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d69e057839221b77)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d69e057839221b77)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d69e057839221b77)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d69e057839221b77)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d69e057839221b77)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d69e057839221b77)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d69e057839221b77)]
    fn rust_d69e057839221b77(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d69e057839221b77"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d69e057839221b77(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D69E057839221B77,
        GROUP_NAME,
        "count_rust_sectname_s_d69e057839221b77"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d69e057839221b77)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d69e057839221b77)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d69e057839221b77)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d69e057839221b77)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d69e057839221b77)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d69e057839221b77)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d69e057839221b77)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d69e057839221b77)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d69e057839221b77)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d69e057839221b77)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d69e057839221b77)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d69e057839221b77)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d69e057839221b77)]
    fn reference_d69e057839221b77(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d69e057839221b77"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a66af0ad15546f8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A66AF0AD15546F8E,
        GROUP_NAME,
        "count_python_pattern_a66af0ad15546f8e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a66af0ad15546f8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a66af0ad15546f8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a66af0ad15546f8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a66af0ad15546f8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a66af0ad15546f8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a66af0ad15546f8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a66af0ad15546f8e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a66af0ad15546f8e)]
    #[bench::space_run(args = (8usize), setup = setup_native_a66af0ad15546f8e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a66af0ad15546f8e)]
    #[bench::alternating(args = (10usize), setup = setup_native_a66af0ad15546f8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a66af0ad15546f8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a66af0ad15546f8e)]
    fn native_a66af0ad15546f8e(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a66af0ad15546f8e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a66af0ad15546f8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A66AF0AD15546F8E,
        GROUP_NAME,
        "count_rust_pattern_a66af0ad15546f8e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a66af0ad15546f8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a66af0ad15546f8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a66af0ad15546f8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a66af0ad15546f8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a66af0ad15546f8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a66af0ad15546f8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a66af0ad15546f8e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a66af0ad15546f8e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a66af0ad15546f8e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a66af0ad15546f8e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a66af0ad15546f8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a66af0ad15546f8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a66af0ad15546f8e)]
    fn rust_a66af0ad15546f8e(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a66af0ad15546f8e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a66af0ad15546f8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A66AF0AD15546F8E,
        GROUP_NAME,
        "count_rust_pattern_a66af0ad15546f8e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a66af0ad15546f8e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a66af0ad15546f8e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a66af0ad15546f8e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a66af0ad15546f8e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a66af0ad15546f8e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a66af0ad15546f8e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a66af0ad15546f8e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a66af0ad15546f8e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a66af0ad15546f8e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a66af0ad15546f8e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a66af0ad15546f8e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a66af0ad15546f8e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a66af0ad15546f8e)]
    fn reference_a66af0ad15546f8e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a66af0ad15546f8e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4f152fa670605010(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4F152FA670605010,
        GROUP_NAME,
        "count_rust_pattern_4f152fa670605010"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4f152fa670605010)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4f152fa670605010)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4f152fa670605010)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4f152fa670605010)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4f152fa670605010)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4f152fa670605010)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4f152fa670605010)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4f152fa670605010)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4f152fa670605010)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4f152fa670605010)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4f152fa670605010)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4f152fa670605010)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4f152fa670605010)]
    fn rust_4f152fa670605010(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4f152fa670605010"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4f152fa670605010(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4F152FA670605010,
        GROUP_NAME,
        "count_rust_pattern_4f152fa670605010"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4f152fa670605010)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4f152fa670605010)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4f152fa670605010)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4f152fa670605010)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4f152fa670605010)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4f152fa670605010)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4f152fa670605010)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4f152fa670605010)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4f152fa670605010)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4f152fa670605010)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4f152fa670605010)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4f152fa670605010)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4f152fa670605010)]
    fn reference_4f152fa670605010(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4f152fa670605010"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c44cd1a715c97f13(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C44CD1A715C97F13,
        GROUP_NAME,
        "count_python_x09_x20_x2f_x3b_c44cd1a715c97f13"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c44cd1a715c97f13)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c44cd1a715c97f13)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c44cd1a715c97f13)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c44cd1a715c97f13)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c44cd1a715c97f13)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c44cd1a715c97f13)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c44cd1a715c97f13)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c44cd1a715c97f13)]
    #[bench::space_run(args = (8usize), setup = setup_native_c44cd1a715c97f13)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c44cd1a715c97f13)]
    #[bench::alternating(args = (10usize), setup = setup_native_c44cd1a715c97f13)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c44cd1a715c97f13)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c44cd1a715c97f13)]
    fn native_c44cd1a715c97f13(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c44cd1a715c97f13"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c44cd1a715c97f13(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C44CD1A715C97F13,
        GROUP_NAME,
        "count_rust_x09_x20_x2f_x3b_c44cd1a715c97f13"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c44cd1a715c97f13)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c44cd1a715c97f13)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c44cd1a715c97f13)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c44cd1a715c97f13)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c44cd1a715c97f13)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c44cd1a715c97f13)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c44cd1a715c97f13)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c44cd1a715c97f13)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c44cd1a715c97f13)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c44cd1a715c97f13)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c44cd1a715c97f13)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c44cd1a715c97f13)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c44cd1a715c97f13)]
    fn rust_c44cd1a715c97f13(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c44cd1a715c97f13"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c44cd1a715c97f13(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C44CD1A715C97F13,
        GROUP_NAME,
        "count_rust_x09_x20_x2f_x3b_c44cd1a715c97f13"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c44cd1a715c97f13)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c44cd1a715c97f13)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c44cd1a715c97f13)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c44cd1a715c97f13)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c44cd1a715c97f13)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c44cd1a715c97f13)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c44cd1a715c97f13)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c44cd1a715c97f13)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c44cd1a715c97f13)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c44cd1a715c97f13)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c44cd1a715c97f13)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c44cd1a715c97f13)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c44cd1a715c97f13)]
    fn reference_c44cd1a715c97f13(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c44cd1a715c97f13"
        );
        std::hint::black_box(result)
    }
    fn setup_native_586bfeda68338320(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_586BFEDA68338320,
        GROUP_NAME,
        "count_python_intel_586bfeda68338320"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_586bfeda68338320)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_586bfeda68338320)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_586bfeda68338320)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_586bfeda68338320)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_586bfeda68338320)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_586bfeda68338320)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_586bfeda68338320)]
    #[bench::zero_run(args = (7usize), setup = setup_native_586bfeda68338320)]
    #[bench::space_run(args = (8usize), setup = setup_native_586bfeda68338320)]
    #[bench::newline_run(args = (9usize), setup = setup_native_586bfeda68338320)]
    #[bench::alternating(args = (10usize), setup = setup_native_586bfeda68338320)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_586bfeda68338320)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_586bfeda68338320)]
    fn native_586bfeda68338320(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_586bfeda68338320"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_586bfeda68338320(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_586BFEDA68338320, GROUP_NAME, "count_rust_intel_586bfeda68338320")]
    #[bench::empty(args = (0usize), setup = setup_rust_586bfeda68338320)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_586bfeda68338320)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_586bfeda68338320)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_586bfeda68338320)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_586bfeda68338320)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_586bfeda68338320)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_586bfeda68338320)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_586bfeda68338320)]
    #[bench::space_run(args = (8usize), setup = setup_rust_586bfeda68338320)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_586bfeda68338320)]
    #[bench::alternating(args = (10usize), setup = setup_rust_586bfeda68338320)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_586bfeda68338320)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_586bfeda68338320)]
    fn rust_586bfeda68338320(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_586bfeda68338320"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_586bfeda68338320(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_586BFEDA68338320,
        GROUP_NAME,
        "count_rust_intel_586bfeda68338320"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_586bfeda68338320)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_586bfeda68338320)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_586bfeda68338320)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_586bfeda68338320)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_586bfeda68338320)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_586bfeda68338320)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_586bfeda68338320)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_586bfeda68338320)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_586bfeda68338320)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_586bfeda68338320)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_586bfeda68338320)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_586bfeda68338320)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_586bfeda68338320)]
    fn reference_586bfeda68338320(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_586bfeda68338320"
        );
        std::hint::black_box(result)
    }
    fn setup_native_44b894ee3091ab29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_44B894EE3091AB29,
        GROUP_NAME,
        "count_python_r_r_44b894ee3091ab29"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_44b894ee3091ab29)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_44b894ee3091ab29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_44b894ee3091ab29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_44b894ee3091ab29)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_44b894ee3091ab29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_44b894ee3091ab29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_44b894ee3091ab29)]
    #[bench::zero_run(args = (7usize), setup = setup_native_44b894ee3091ab29)]
    #[bench::space_run(args = (8usize), setup = setup_native_44b894ee3091ab29)]
    #[bench::newline_run(args = (9usize), setup = setup_native_44b894ee3091ab29)]
    #[bench::alternating(args = (10usize), setup = setup_native_44b894ee3091ab29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_44b894ee3091ab29)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_44b894ee3091ab29)]
    fn native_44b894ee3091ab29(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_44b894ee3091ab29"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_44b894ee3091ab29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_44B894EE3091AB29, GROUP_NAME, "count_rust_r_r_44b894ee3091ab29")]
    #[bench::empty(args = (0usize), setup = setup_rust_44b894ee3091ab29)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_44b894ee3091ab29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_44b894ee3091ab29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_44b894ee3091ab29)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_44b894ee3091ab29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_44b894ee3091ab29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_44b894ee3091ab29)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_44b894ee3091ab29)]
    #[bench::space_run(args = (8usize), setup = setup_rust_44b894ee3091ab29)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_44b894ee3091ab29)]
    #[bench::alternating(args = (10usize), setup = setup_rust_44b894ee3091ab29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_44b894ee3091ab29)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_44b894ee3091ab29)]
    fn rust_44b894ee3091ab29(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_44b894ee3091ab29"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_44b894ee3091ab29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_44B894EE3091AB29,
        GROUP_NAME,
        "count_rust_r_r_44b894ee3091ab29"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_44b894ee3091ab29)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_44b894ee3091ab29)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_44b894ee3091ab29)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_44b894ee3091ab29)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_44b894ee3091ab29)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_44b894ee3091ab29)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_44b894ee3091ab29)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_44b894ee3091ab29)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_44b894ee3091ab29)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_44b894ee3091ab29)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_44b894ee3091ab29)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_44b894ee3091ab29)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_44b894ee3091ab29)]
    fn reference_44b894ee3091ab29(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_44b894ee3091ab29"
        );
        std::hint::black_box(result)
    }
    fn setup_native_70a7be7fceddf20d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_70A7BE7FCEDDF20D,
        GROUP_NAME,
        "count_python_s_w_s_s_70a7be7fceddf20d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_70a7be7fceddf20d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_70a7be7fceddf20d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_70a7be7fceddf20d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_70a7be7fceddf20d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_70a7be7fceddf20d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_70a7be7fceddf20d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_70a7be7fceddf20d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_70a7be7fceddf20d)]
    #[bench::space_run(args = (8usize), setup = setup_native_70a7be7fceddf20d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_70a7be7fceddf20d)]
    #[bench::alternating(args = (10usize), setup = setup_native_70a7be7fceddf20d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_70a7be7fceddf20d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_70a7be7fceddf20d)]
    fn native_70a7be7fceddf20d(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_70a7be7fceddf20d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_70a7be7fceddf20d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_70A7BE7FCEDDF20D,
        GROUP_NAME,
        "count_rust_s_w_s_s_70a7be7fceddf20d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_70a7be7fceddf20d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_70a7be7fceddf20d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_70a7be7fceddf20d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_70a7be7fceddf20d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_70a7be7fceddf20d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_70a7be7fceddf20d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_70a7be7fceddf20d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_70a7be7fceddf20d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_70a7be7fceddf20d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_70a7be7fceddf20d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_70a7be7fceddf20d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_70a7be7fceddf20d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_70a7be7fceddf20d)]
    fn rust_70a7be7fceddf20d(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_70a7be7fceddf20d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_70a7be7fceddf20d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_70A7BE7FCEDDF20D,
        GROUP_NAME,
        "count_rust_s_w_s_s_70a7be7fceddf20d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_70a7be7fceddf20d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_70a7be7fceddf20d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_70a7be7fceddf20d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_70a7be7fceddf20d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_70a7be7fceddf20d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_70a7be7fceddf20d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_70a7be7fceddf20d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_70a7be7fceddf20d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_70a7be7fceddf20d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_70a7be7fceddf20d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_70a7be7fceddf20d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_70a7be7fceddf20d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_70a7be7fceddf20d)]
    fn reference_70a7be7fceddf20d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_70a7be7fceddf20d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ed8c4d5357f9c704(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ED8C4D5357F9C704,
        GROUP_NAME,
        "count_python_s_0_9_s_ed8c4d5357f9c704"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ed8c4d5357f9c704)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ed8c4d5357f9c704)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ed8c4d5357f9c704)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ed8c4d5357f9c704)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ed8c4d5357f9c704)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ed8c4d5357f9c704)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ed8c4d5357f9c704)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ed8c4d5357f9c704)]
    #[bench::space_run(args = (8usize), setup = setup_native_ed8c4d5357f9c704)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ed8c4d5357f9c704)]
    #[bench::alternating(args = (10usize), setup = setup_native_ed8c4d5357f9c704)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ed8c4d5357f9c704)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ed8c4d5357f9c704)]
    fn native_ed8c4d5357f9c704(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ed8c4d5357f9c704"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ed8c4d5357f9c704(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ED8C4D5357F9C704,
        GROUP_NAME,
        "count_rust_s_0_9_s_ed8c4d5357f9c704"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ed8c4d5357f9c704)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ed8c4d5357f9c704)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ed8c4d5357f9c704)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ed8c4d5357f9c704)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ed8c4d5357f9c704)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ed8c4d5357f9c704)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ed8c4d5357f9c704)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ed8c4d5357f9c704)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ed8c4d5357f9c704)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ed8c4d5357f9c704)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ed8c4d5357f9c704)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ed8c4d5357f9c704)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ed8c4d5357f9c704)]
    fn rust_ed8c4d5357f9c704(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ed8c4d5357f9c704"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ed8c4d5357f9c704(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ED8C4D5357F9C704,
        GROUP_NAME,
        "count_rust_s_0_9_s_ed8c4d5357f9c704"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ed8c4d5357f9c704)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ed8c4d5357f9c704)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ed8c4d5357f9c704)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ed8c4d5357f9c704)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ed8c4d5357f9c704)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ed8c4d5357f9c704)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ed8c4d5357f9c704)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ed8c4d5357f9c704)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ed8c4d5357f9c704)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ed8c4d5357f9c704)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ed8c4d5357f9c704)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ed8c4d5357f9c704)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ed8c4d5357f9c704)]
    fn reference_ed8c4d5357f9c704(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ed8c4d5357f9c704"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bb5b3c8da4488777(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BB5B3C8DA4488777,
        GROUP_NAME,
        "count_rust_pattern_bb5b3c8da4488777"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bb5b3c8da4488777)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bb5b3c8da4488777)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bb5b3c8da4488777)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bb5b3c8da4488777)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bb5b3c8da4488777)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bb5b3c8da4488777)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bb5b3c8da4488777)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bb5b3c8da4488777)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bb5b3c8da4488777)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bb5b3c8da4488777)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bb5b3c8da4488777)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bb5b3c8da4488777)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bb5b3c8da4488777)]
    fn rust_bb5b3c8da4488777(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bb5b3c8da4488777"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bb5b3c8da4488777(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BB5B3C8DA4488777,
        GROUP_NAME,
        "count_rust_pattern_bb5b3c8da4488777"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bb5b3c8da4488777)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bb5b3c8da4488777)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bb5b3c8da4488777)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bb5b3c8da4488777)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bb5b3c8da4488777)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bb5b3c8da4488777)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bb5b3c8da4488777)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bb5b3c8da4488777)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bb5b3c8da4488777)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bb5b3c8da4488777)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bb5b3c8da4488777)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bb5b3c8da4488777)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bb5b3c8da4488777)]
    fn reference_bb5b3c8da4488777(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bb5b3c8da4488777"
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
                criterion::BenchmarkId::new(NATIVE_047F2787DC1C1FFA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_047f2787dc1c1ffa(regime);
                    bencher.iter(|| native_047f2787dc1c1ffa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_047F2787DC1C1FFA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_047f2787dc1c1ffa(regime);
                    bencher.iter(|| rust_047f2787dc1c1ffa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_047F2787DC1C1FFA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_047f2787dc1c1ffa(regime);
                    bencher.iter(|| reference_047f2787dc1c1ffa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_49DA61D5AD351EFE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_49da61d5ad351efe(regime);
                    bencher.iter(|| rust_49da61d5ad351efe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_49DA61D5AD351EFE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_49da61d5ad351efe(regime);
                    bencher.iter(|| reference_49da61d5ad351efe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6BE75A1D8795F2A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6be75a1d8795f2a3(regime);
                    bencher.iter(|| native_6be75a1d8795f2a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6BE75A1D8795F2A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6be75a1d8795f2a3(regime);
                    bencher.iter(|| rust_6be75a1d8795f2a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6BE75A1D8795F2A3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6be75a1d8795f2a3(regime);
                    bencher.iter(|| reference_6be75a1d8795f2a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D82C319958262772.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d82c319958262772(regime);
                    bencher.iter(|| rust_d82c319958262772(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D82C319958262772.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d82c319958262772(regime);
                    bencher.iter(|| reference_d82c319958262772(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A00789A0FDFA4C8B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a00789a0fdfa4c8b(regime);
                    bencher.iter(|| native_a00789a0fdfa4c8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A00789A0FDFA4C8B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a00789a0fdfa4c8b(regime);
                    bencher.iter(|| rust_a00789a0fdfa4c8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A00789A0FDFA4C8B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a00789a0fdfa4c8b(regime);
                    bencher.iter(|| reference_a00789a0fdfa4c8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E73D4A0704A5F5C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e73d4a0704a5f5c3(regime);
                    bencher.iter(|| native_e73d4a0704a5f5c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E73D4A0704A5F5C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e73d4a0704a5f5c3(regime);
                    bencher.iter(|| rust_e73d4a0704a5f5c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E73D4A0704A5F5C3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e73d4a0704a5f5c3(regime);
                    bencher.iter(|| reference_e73d4a0704a5f5c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_02A79C30DCA84094.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_02a79c30dca84094(regime);
                    bencher.iter(|| native_02a79c30dca84094(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_02A79C30DCA84094.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_02a79c30dca84094(regime);
                    bencher.iter(|| rust_02a79c30dca84094(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_02A79C30DCA84094.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_02a79c30dca84094(regime);
                    bencher.iter(|| reference_02a79c30dca84094(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C0A3094C8BA22291.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c0a3094c8ba22291(regime);
                    bencher.iter(|| native_c0a3094c8ba22291(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C0A3094C8BA22291.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c0a3094c8ba22291(regime);
                    bencher.iter(|| rust_c0a3094c8ba22291(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C0A3094C8BA22291.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c0a3094c8ba22291(regime);
                    bencher.iter(|| reference_c0a3094c8ba22291(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1123663F2868996B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1123663f2868996b(regime);
                    bencher.iter(|| rust_1123663f2868996b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1123663F2868996B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1123663f2868996b(regime);
                    bencher.iter(|| reference_1123663f2868996b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2CBE7C1A57BCA625.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2cbe7c1a57bca625(regime);
                    bencher.iter(|| rust_2cbe7c1a57bca625(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2CBE7C1A57BCA625.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2cbe7c1a57bca625(regime);
                    bencher.iter(|| reference_2cbe7c1a57bca625(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5918BF7FA705E874.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5918bf7fa705e874(regime);
                    bencher.iter(|| rust_5918bf7fa705e874(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5918BF7FA705E874.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5918bf7fa705e874(regime);
                    bencher.iter(|| reference_5918bf7fa705e874(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1845CE2A9BE126F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1845ce2a9be126f2(regime);
                    bencher.iter(|| native_1845ce2a9be126f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1845CE2A9BE126F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1845ce2a9be126f2(regime);
                    bencher.iter(|| rust_1845ce2a9be126f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1845CE2A9BE126F2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1845ce2a9be126f2(regime);
                    bencher.iter(|| reference_1845ce2a9be126f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_74A91A9F7FB1AB34.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_74a91a9f7fb1ab34(regime);
                    bencher.iter(|| native_74a91a9f7fb1ab34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_74A91A9F7FB1AB34.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_74a91a9f7fb1ab34(regime);
                    bencher.iter(|| rust_74a91a9f7fb1ab34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_74A91A9F7FB1AB34.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_74a91a9f7fb1ab34(regime);
                    bencher.iter(|| reference_74a91a9f7fb1ab34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_032AA67075793258.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_032aa67075793258(regime);
                    bencher.iter(|| rust_032aa67075793258(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_032AA67075793258.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_032aa67075793258(regime);
                    bencher.iter(|| reference_032aa67075793258(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_559E62CDC6AA022E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_559e62cdc6aa022e(regime);
                    bencher.iter(|| rust_559e62cdc6aa022e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_559E62CDC6AA022E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_559e62cdc6aa022e(regime);
                    bencher.iter(|| reference_559e62cdc6aa022e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_41561AED486B1958.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_41561aed486b1958(regime);
                    bencher.iter(|| native_41561aed486b1958(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_41561AED486B1958.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_41561aed486b1958(regime);
                    bencher.iter(|| rust_41561aed486b1958(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_41561AED486B1958.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_41561aed486b1958(regime);
                    bencher.iter(|| reference_41561aed486b1958(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8C4E0A8DC3EB0783.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8c4e0a8dc3eb0783(regime);
                    bencher.iter(|| native_8c4e0a8dc3eb0783(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8C4E0A8DC3EB0783.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8c4e0a8dc3eb0783(regime);
                    bencher.iter(|| rust_8c4e0a8dc3eb0783(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8C4E0A8DC3EB0783.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8c4e0a8dc3eb0783(regime);
                    bencher.iter(|| reference_8c4e0a8dc3eb0783(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C2851252848764C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c2851252848764c4(regime);
                    bencher.iter(|| rust_c2851252848764c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C2851252848764C4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c2851252848764c4(regime);
                    bencher.iter(|| reference_c2851252848764c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_293E269E1D139D84.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_293e269e1d139d84(regime);
                    bencher.iter(|| rust_293e269e1d139d84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_293E269E1D139D84.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_293e269e1d139d84(regime);
                    bencher.iter(|| reference_293e269e1d139d84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D5CA4E1EC222B36D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d5ca4e1ec222b36d(regime);
                    bencher.iter(|| rust_d5ca4e1ec222b36d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D5CA4E1EC222B36D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d5ca4e1ec222b36d(regime);
                    bencher.iter(|| reference_d5ca4e1ec222b36d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6657E317F0D32801.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6657e317f0d32801(regime);
                    bencher.iter(|| native_6657e317f0d32801(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6657E317F0D32801.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6657e317f0d32801(regime);
                    bencher.iter(|| rust_6657e317f0d32801(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6657E317F0D32801.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6657e317f0d32801(regime);
                    bencher.iter(|| reference_6657e317f0d32801(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8B9CDAFC6E15D835.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8b9cdafc6e15d835(regime);
                    bencher.iter(|| native_8b9cdafc6e15d835(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8B9CDAFC6E15D835.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8b9cdafc6e15d835(regime);
                    bencher.iter(|| rust_8b9cdafc6e15d835(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8B9CDAFC6E15D835.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8b9cdafc6e15d835(regime);
                    bencher.iter(|| reference_8b9cdafc6e15d835(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B619B3F6C8602773.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b619b3f6c8602773(regime);
                    bencher.iter(|| native_b619b3f6c8602773(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B619B3F6C8602773.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b619b3f6c8602773(regime);
                    bencher.iter(|| rust_b619b3f6c8602773(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B619B3F6C8602773.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b619b3f6c8602773(regime);
                    bencher.iter(|| reference_b619b3f6c8602773(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D69E057839221B77.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d69e057839221b77(regime);
                    bencher.iter(|| native_d69e057839221b77(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D69E057839221B77.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d69e057839221b77(regime);
                    bencher.iter(|| rust_d69e057839221b77(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D69E057839221B77.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d69e057839221b77(regime);
                    bencher.iter(|| reference_d69e057839221b77(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A66AF0AD15546F8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a66af0ad15546f8e(regime);
                    bencher.iter(|| native_a66af0ad15546f8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A66AF0AD15546F8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a66af0ad15546f8e(regime);
                    bencher.iter(|| rust_a66af0ad15546f8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A66AF0AD15546F8E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a66af0ad15546f8e(regime);
                    bencher.iter(|| reference_a66af0ad15546f8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4F152FA670605010.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4f152fa670605010(regime);
                    bencher.iter(|| rust_4f152fa670605010(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4F152FA670605010.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4f152fa670605010(regime);
                    bencher.iter(|| reference_4f152fa670605010(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C44CD1A715C97F13.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c44cd1a715c97f13(regime);
                    bencher.iter(|| native_c44cd1a715c97f13(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C44CD1A715C97F13.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c44cd1a715c97f13(regime);
                    bencher.iter(|| rust_c44cd1a715c97f13(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C44CD1A715C97F13.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c44cd1a715c97f13(regime);
                    bencher.iter(|| reference_c44cd1a715c97f13(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_586BFEDA68338320.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_586bfeda68338320(regime);
                    bencher.iter(|| native_586bfeda68338320(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_586BFEDA68338320.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_586bfeda68338320(regime);
                    bencher.iter(|| rust_586bfeda68338320(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_586BFEDA68338320.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_586bfeda68338320(regime);
                    bencher.iter(|| reference_586bfeda68338320(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_44B894EE3091AB29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_44b894ee3091ab29(regime);
                    bencher.iter(|| native_44b894ee3091ab29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_44B894EE3091AB29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_44b894ee3091ab29(regime);
                    bencher.iter(|| rust_44b894ee3091ab29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_44B894EE3091AB29.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_44b894ee3091ab29(regime);
                    bencher.iter(|| reference_44b894ee3091ab29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_70A7BE7FCEDDF20D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_70a7be7fceddf20d(regime);
                    bencher.iter(|| native_70a7be7fceddf20d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_70A7BE7FCEDDF20D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_70a7be7fceddf20d(regime);
                    bencher.iter(|| rust_70a7be7fceddf20d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_70A7BE7FCEDDF20D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_70a7be7fceddf20d(regime);
                    bencher.iter(|| reference_70a7be7fceddf20d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ED8C4D5357F9C704.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ed8c4d5357f9c704(regime);
                    bencher.iter(|| native_ed8c4d5357f9c704(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ED8C4D5357F9C704.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ed8c4d5357f9c704(regime);
                    bencher.iter(|| rust_ed8c4d5357f9c704(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ED8C4D5357F9C704.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ed8c4d5357f9c704(regime);
                    bencher.iter(|| reference_ed8c4d5357f9c704(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BB5B3C8DA4488777.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bb5b3c8da4488777(regime);
                    bencher.iter(|| rust_bb5b3c8da4488777(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BB5B3C8DA4488777.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bb5b3c8da4488777(regime);
                    bencher.iter(|| reference_bb5b3c8da4488777(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_047F2787DC1C1FFA , RUST_047F2787DC1C1FFA , REFERENCE_047F2787DC1C1FFA , RUST_49DA61D5AD351EFE , REFERENCE_49DA61D5AD351EFE , NATIVE_6BE75A1D8795F2A3 , RUST_6BE75A1D8795F2A3 , REFERENCE_6BE75A1D8795F2A3 , RUST_D82C319958262772 , REFERENCE_D82C319958262772 , NATIVE_A00789A0FDFA4C8B , RUST_A00789A0FDFA4C8B , REFERENCE_A00789A0FDFA4C8B , NATIVE_E73D4A0704A5F5C3 , RUST_E73D4A0704A5F5C3 , REFERENCE_E73D4A0704A5F5C3 , NATIVE_02A79C30DCA84094 , RUST_02A79C30DCA84094 , REFERENCE_02A79C30DCA84094 , NATIVE_C0A3094C8BA22291 , RUST_C0A3094C8BA22291 , REFERENCE_C0A3094C8BA22291 , RUST_1123663F2868996B , REFERENCE_1123663F2868996B , RUST_2CBE7C1A57BCA625 , REFERENCE_2CBE7C1A57BCA625 , RUST_5918BF7FA705E874 , REFERENCE_5918BF7FA705E874 , NATIVE_1845CE2A9BE126F2 , RUST_1845CE2A9BE126F2 , REFERENCE_1845CE2A9BE126F2 , NATIVE_74A91A9F7FB1AB34 , RUST_74A91A9F7FB1AB34 , REFERENCE_74A91A9F7FB1AB34 , RUST_032AA67075793258 , REFERENCE_032AA67075793258 , RUST_559E62CDC6AA022E , REFERENCE_559E62CDC6AA022E , NATIVE_41561AED486B1958 , RUST_41561AED486B1958 , REFERENCE_41561AED486B1958 , NATIVE_8C4E0A8DC3EB0783 , RUST_8C4E0A8DC3EB0783 , REFERENCE_8C4E0A8DC3EB0783 , RUST_C2851252848764C4 , REFERENCE_C2851252848764C4 , RUST_293E269E1D139D84 , REFERENCE_293E269E1D139D84 , RUST_D5CA4E1EC222B36D , REFERENCE_D5CA4E1EC222B36D , NATIVE_6657E317F0D32801 , RUST_6657E317F0D32801 , REFERENCE_6657E317F0D32801 , NATIVE_8B9CDAFC6E15D835 , RUST_8B9CDAFC6E15D835 , REFERENCE_8B9CDAFC6E15D835 , NATIVE_B619B3F6C8602773 , RUST_B619B3F6C8602773 , REFERENCE_B619B3F6C8602773 , NATIVE_D69E057839221B77 , RUST_D69E057839221B77 , REFERENCE_D69E057839221B77 , NATIVE_A66AF0AD15546F8E , RUST_A66AF0AD15546F8E , REFERENCE_A66AF0AD15546F8E , RUST_4F152FA670605010 , REFERENCE_4F152FA670605010 , NATIVE_C44CD1A715C97F13 , RUST_C44CD1A715C97F13 , REFERENCE_C44CD1A715C97F13 , NATIVE_586BFEDA68338320 , RUST_586BFEDA68338320 , REFERENCE_586BFEDA68338320 , NATIVE_44B894EE3091AB29 , RUST_44B894EE3091AB29 , REFERENCE_44B894EE3091AB29 , NATIVE_70A7BE7FCEDDF20D , RUST_70A7BE7FCEDDF20D , REFERENCE_70A7BE7FCEDDF20D , NATIVE_ED8C4D5357F9C704 , RUST_ED8C4D5357F9C704 , REFERENCE_ED8C4D5357F9C704 , RUST_BB5B3C8DA4488777 , REFERENCE_BB5B3C8DA4488777] , } , } ,);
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
