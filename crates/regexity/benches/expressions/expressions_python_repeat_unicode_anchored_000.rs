//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_repeat_unicode_anchored_000";
regexity::regex!(
    Native0,
    "(\\bfetch\\s+\\w[^;\\r\\n\\'\"]+)",
    dialect = Python
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(\\bfetch\\s+\\w[^;\\r\\n\\'\"]+)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "(^0x[\\da-f]{8})\\s*=\\s*([\\da-f]{32})",
    dialect = Python
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "(^0x[\\da-f]{8})\\s*=\\s*([\\da-f]{32})",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "([\\+\\-]\\d{2})([\\d\\.]+)$", dialect = Python);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "([\\+\\-]\\d{2})([\\d\\.]+)$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "([A-Z]+\\d+)$", dialect = Python);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "([A-Z]+\\d+)$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "(?P<option>[^:=][^:=]*)\\s*(?P<vi>[:=])\\s*(?P<value>.*)$",
    dialect = Python
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "(?P<option>[^:=][^:=]*)\\s*(?P<vi>[:=])\\s*(?P<value>.*)$",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "(<img\\b[^>]*\\bsrc=\")([^\"]+)(\")",
    dialect = Python
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(<img\\b[^>]*\\bsrc=\")([^\"]+)(\")", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "(?P<name>[\\w .-]+)\\s*\\(\\s*(?P<ver>[^\\s)]+)\\)$",
    dialect = Python
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "(?P<name>[\\w .-]+)\\s*\\(\\s*(?P<ver>[^\\s)]+)\\)$",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "(.+)\\s*-\\s*BBC.*?$", dialect = Python);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(.+)\\s*-\\s*BBC.*?$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "(.+)\\.(\\w*)$", dialect = Python);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(.+)\\.(\\w*)$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "(.*)\\.(\\d+)$", dialect = Python);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "(.*)\\.(\\d+)$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "(nextval\\(')([^']+)('.*$)", dialect = Python);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "(nextval\\(')([^']+)('.*$)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "(-)(\\d+)$", dialect = Python);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "(-)(\\d+)$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "(/upload)/.+(/angel-app/.+)$", dialect = Python);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "(/upload)/.+(/angel-app/.+)$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^([A-Za-z_0-9][A-Za-z_0-9 .-]*): (\\d+) assertion\\(s\\), (\\d+) failure\\(s\\)$",
    dialect = Python
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^([A-Za-z_0-9][A-Za-z_0-9 .-]*): (\\d+) assertion\\(s\\), (\\d+) failure\\(s\\)$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^(?P<name>[a-zA-Z_]\\w*)$", dialect = Python);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^(?P<name>[a-zA-Z_]\\w*)$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^(?P<name>[a-zA-Z_][\\w.]*)$", dialect = Python);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^(?P<name>[a-zA-Z_][\\w.]*)$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^(?P<det>[A-Za-z]+\\d+)_(?P<ymd>\\d{8})_(?P<hm>\\d{4,6})_(?P<rest>.+)（(?P<dur>.+)）$",
    dialect = Python
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "^(?P<det>[A-Za-z]+\\d+)_(?P<ymd>\\d{8})_(?P<hm>\\d{4,6})_(?P<rest>.+)（(?P<dur>.+)）$",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^([^\\s]+\\s*)", dialect = Python);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^([^\\s]+\\s*)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^([^>]+>)(.*\\n?)", dialect = Python);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^([^>]+>)(.*\\n?)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^(.+\\.zip)[/|\\\\](ansible[/|\\\\]modules[/|\\\\].+\\.py)$",
    dialect = Python
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "^(.+\\.zip)[/|\\\\](ansible[/|\\\\]modules[/|\\\\].+\\.py)$",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^([^.]+\\.[^.]+\\.[^#]+)#([a-z]+):(.*)$",
    dialect = Python
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "^([^.]+\\.[^.]+\\.[^#]+)#([a-z]+):(.*)$",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^(#+ .+?)$", dialect = Python);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^(#+ .+?)$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^(\\d*\\.?\\d*)\\s*(\\S*)$", dialect = Python);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^(\\d*\\.?\\d*)\\s*(\\S*)$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^([^>]*>)(.*\\n?)", dialect = Python);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^([^>]*>)(.*\\n?)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^(.*\\.)(\\d+)(.*)$", dialect = Python);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^(.*\\.)(\\d+)(.*)$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^(?P<bucket>arn:(aws).*:s3-object-lambda:[a-z\\-0-9]+:[0-9]{12}:accesspoint[/:][a-zA-Z0-9\\-]{1,63})[/:]?(?P<key>.*)$",
    dialect = Python
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "^(?P<bucket>arn:(aws).*:s3-object-lambda:[a-z\\-0-9]+:[0-9]{12}:accesspoint[/:][a-zA-Z0-9\\-]{1,63})[/:]?(?P<key>.*)$",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^(?P<bucket>arn:(aws).*:s3-outposts:[a-z\\-0-9]+:[0-9]{12}:outpost[/:][a-zA-Z0-9\\-]{1,63}[/:]accesspoint[/:][a-zA-Z0-9\\-]{1,63})[/:]?(?P<key>.*)$",
    dialect = Python
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^(?P<bucket>arn:(aws).*:s3-outposts:[a-z\\-0-9]+:[0-9]{12}:outpost[/:][a-zA-Z0-9\\-]{1,63}[/:]accesspoint[/:][a-zA-Z0-9\\-]{1,63})[/:]?(?P<key>.*)$",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^(?P<bucket>arn:(aws).*:s3-outposts:[a-z\\-0-9]+:[0-9]{12}:outpost[/:][a-zA-Z0-9\\-]{1,63}[/:]bucket[/:][a-zA-Z0-9\\-]{1,63})[/:]?(?P<key>.*)$",
    dialect = Python
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "^(?P<bucket>arn:(aws).*:s3-outposts:[a-z\\-0-9]+:[0-9]{12}:outpost[/:][a-zA-Z0-9\\-]{1,63}[/:]bucket[/:][a-zA-Z0-9\\-]{1,63})[/:]?(?P<key>.*)$",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "^(?P<bucket>arn:(aws).*:s3:[a-z\\-0-9]*:[0-9]{12}:accesspoint[:/][^/]+)/?(?P<key>.*)$",
    dialect = Python
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "^(?P<bucket>arn:(aws).*:s3:[a-z\\-0-9]*:[0-9]{12}:accesspoint[:/][^/]+)/?(?P<key>.*)$",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "^(?P<url>rtmp://[^/]+/(?P<app>.+/))(?P<play_path>mp4:.+)$",
    dialect = Python
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "^(?P<url>rtmp://[^/]+/(?P<app>.+/))(?P<play_path>mp4:.+)$",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^(\\([^)]*\\))(\\s*)", dialect = Python);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^(\\([^)]*\\))(\\s*)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^(\\(.*\\))\\s+->\\s+(.*)$", dialect = Python);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^(\\(.*\\))\\s+->\\s+(.*)$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 15574usize,
        id: "41dd024928f69e9c",
        pattern: "(\\bfetch\\s+\\w[^;\\r\\n\\'\"]+)",
        engine: "Python re",
        url: "https://github.com/javierbq/RayMol/blob/bd36eb7a74c9a11a2fcd33e1a8dc6e745c353ad7/modules/pymol/commanding.py#L95",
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
        index: 2890usize,
        id: "78b83a580e677469",
        pattern: "(^0x[\\da-f]{8})\\s*=\\s*([\\da-f]{32})",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/_core/code_generators/genapi.py#L531",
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
        index: 2397usize,
        id: "718c5fdb97e988b0",
        pattern: "([\\+\\-]\\d{2})([\\d\\.]+)$",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/dialects/mssql/pyodbc.py#L497",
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
        index: 15524usize,
        id: "e4bacb2a2700f7c4",
        pattern: "([A-Z]+\\d+)$",
        engine: "Python re",
        url: "https://github.com/horrible-gh/FlowGate/blob/05ce6b829b6a8c74df56ac6fd81ad17840bfa512/server/modules/flow_gate/api/token_routes.py#L438",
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
        index: 1409usize,
        id: "ed756dbddc221c81",
        pattern: "(?P<option>[^:=][^:=]*)\\s*(?P<vi>[:=])\\s*(?P<value>.*)$",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/customizations/configure/writer.py#L21",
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
        index: 14952usize,
        id: "ac57d21ee6f61413",
        pattern: "(<img\\b[^>]*\\bsrc=\")([^\"]+)(\")",
        engine: "Python re",
        url: "https://github.com/SigProfilerSuite/SigProfilerMatrixGenerator/blob/c790cd11f3e3b652552111048d3202008bf0afc1/mkdocs_hooks.py#L11",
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
        index: 1406usize,
        id: "b40ac2f85dcb22ae",
        pattern: "(?P<name>[\\w .-]+)\\s*\\(\\s*(?P<ver>[^\\s)]+)\\)$",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/distlib/util.py#L882",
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
        index: 716usize,
        id: "9d4090ad0916b0ee",
        pattern: "(.+)\\s*-\\s*BBC.*?$",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/bbc.py#L953",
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
        index: 707usize,
        id: "213d6837d3893059",
        pattern: "(.+)\\.(\\w*)$",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/core/completer.py#L1233",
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
        index: 658usize,
        id: "6702241b9501cbe4",
        pattern: "(.*)\\.(\\d+)$",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/model_debugging_utils.py#L181",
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
        index: 3156usize,
        id: "3ab1d7e0d63c32f8",
        pattern: "(nextval\\(')([^']+)('.*$)",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/dialects/postgresql/base.py#L4714",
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
        index: 619usize,
        id: "d6612ce04d0ed2a1",
        pattern: "(-)(\\d+)$",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/core/magics/osm.py#L347",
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
        index: 740usize,
        id: "7fd8f33ff4b9252d",
        pattern: "(/upload)/.+(/angel-app/.+)$",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/angel.py#L54",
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
        index: 15464usize,
        id: "2a8940abe8d9717f",
        pattern: "^([A-Za-z_0-9][A-Za-z_0-9 .-]*): (\\d+) assertion\\(s\\), (\\d+) failure\\(s\\)$",
        engine: "Python re",
        url: "https://github.com/metacraft-labs/aztec-avm-runtime/blob/410d76cf31f6c780656e57a776e46f4794f169bc/scratchpad/campaign/m29-review-sweep-sum.py#L26",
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
        index: 15027usize,
        id: "347699a39be7c808",
        pattern: "^(?P<name>[a-zA-Z_]\\w*)$",
        engine: "Python re",
        url: "https://github.com/aradi/fypp/blob/fc255be56ee2b0ad5833ecb567a477db2cc61167/src/fypp.py#L115",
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
        index: 15028usize,
        id: "e44e2e4aad4f05dc",
        pattern: "^(?P<name>[a-zA-Z_][\\w.]*)$",
        engine: "Python re",
        url: "https://github.com/aradi/fypp/blob/fc255be56ee2b0ad5833ecb567a477db2cc61167/src/fypp.py#L117",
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
        index: 15144usize,
        id: "ecc0358cb51b21de",
        pattern: "^(?P<det>[A-Za-z]+\\d+)_(?P<ymd>\\d{8})_(?P<hm>\\d{4,6})_(?P<rest>.+)（(?P<dur>.+)）$",
        engine: "Python re",
        url: "https://github.com/32Lwk/KEK_summer/blob/65c24d81801fe062d0cf5009ecd5b8313eb04173/03_今年度用/_plot_mca.py#L392",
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
        index: 15378usize,
        id: "524f8f281a6672bb",
        pattern: "^([^\\s]+\\s*)",
        engine: "Python re",
        url: "https://github.com/Narayan201120/promptops/blob/3e0b002bfa22ec79e006cf943e4103abf69334e9/backend/.venv/Lib/site-packages/prompt_toolkit/document.py#L36",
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
        index: 15503usize,
        id: "c92877ffc79cf2d5",
        pattern: "^([^>]+>)(.*\\n?)",
        engine: "Python re",
        url: "https://github.com/zekriHichem/IloveFlask/blob/2cda9782244847ef5b4f8bbdb5eda66d35498b2f/venv/Lib/site-packages/pygments/lexers/shell.py#L647",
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
        index: 15456usize,
        id: "28af5d88b91d70df",
        pattern: "^(.+\\.zip)[/|\\\\](ansible[/|\\\\]modules[/|\\\\].+\\.py)$",
        engine: "Python re",
        url: "https://github.com/NL2Code/CodeS/blob/0b624ab4ef22b0d9d223f274a986eb27fe090c88/repos/PySnooper-master/pysnooper/tracer.py#L23",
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
        index: 9773usize,
        id: "a2149cf9d09934e4",
        pattern: "^([^.]+\\.[^.]+\\.[^#]+)#([a-z]+):(.*)$",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/cli/doc.py#L473",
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
        index: 8739usize,
        id: "5ff0da95c8dae5fc",
        pattern: "^(#+ .+?)$",
        engine: "Python re",
        url: "https://github.com/pydantic/pydantic/blob/952c239fadf1f64e5d29cbf15d1696548d8ac53c/release/prepare.py#L78",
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
        index: 9946usize,
        id: "b0c4f8ff3acbfe50",
        pattern: "^(\\d*\\.?\\d*)\\s*(\\S*)$",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/writers/html5.py#L36",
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
        index: 15502usize,
        id: "77077a620080f814",
        pattern: "^([^>]*>)(.*\\n?)",
        engine: "Python re",
        url: "https://github.com/zekriHichem/IloveFlask/blob/2cda9782244847ef5b4f8bbdb5eda66d35498b2f/venv/Lib/site-packages/pygments/lexers/shell.py#L561",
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
        index: 15078usize,
        id: "0bc40a11652e1339",
        pattern: "^(.*\\.)(\\d+)(.*)$",
        engine: "Python re",
        url: "https://github.com/abrignoni/ALEAPP/blob/cd6c287786cdd35a67af17c590fbdfef418e9226/scripts/artifacts/simplexChat.py#L184",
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
        index: 9474usize,
        id: "d6c11268b44f396e",
        pattern: "^(?P<bucket>arn:(aws).*:s3-object-lambda:[a-z\\-0-9]+:[0-9]{12}:accesspoint[/:][a-zA-Z0-9\\-]{1,63})[/:]?(?P<key>.*)$",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/customizations/s3/utils.py#L61",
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
        index: 9475usize,
        id: "b78b213802242c33",
        pattern: "^(?P<bucket>arn:(aws).*:s3-outposts:[a-z\\-0-9]+:[0-9]{12}:outpost[/:][a-zA-Z0-9\\-]{1,63}[/:]accesspoint[/:][a-zA-Z0-9\\-]{1,63})[/:]?(?P<key>.*)$",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/customizations/s3/utils.py#L50",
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
        index: 9476usize,
        id: "dcd6f53efef884ff",
        pattern: "^(?P<bucket>arn:(aws).*:s3-outposts:[a-z\\-0-9]+:[0-9]{12}:outpost[/:][a-zA-Z0-9\\-]{1,63}[/:]bucket[/:][a-zA-Z0-9\\-]{1,63})[/:]?(?P<key>.*)$",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/customizations/s3/utils.py#L55",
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
        index: 9477usize,
        id: "083dc1a82518d950",
        pattern: "^(?P<bucket>arn:(aws).*:s3:[a-z\\-0-9]*:[0-9]{12}:accesspoint[:/][^/]+)/?(?P<key>.*)$",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/customizations/s3/utils.py#L46",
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
        index: 9505usize,
        id: "63946bc781c8da45",
        pattern: "^(?P<url>rtmp://[^/]+/(?P<app>.+/))(?P<play_path>mp4:.+)$",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/canalc2.py#L38",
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
        index: 15500usize,
        id: "376609092aa2c718",
        pattern: "^(\\([^)]*\\))(\\s*)",
        engine: "Python re",
        url: "https://github.com/zekriHichem/IloveFlask/blob/2cda9782244847ef5b4f8bbdb5eda66d35498b2f/venv/Lib/site-packages/pygments/lexers/shell.py#L159",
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
        index: 9884usize,
        id: "141c2f7cedaf4f43",
        pattern: "^(\\(.*\\))\\s+->\\s+(.*)$",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/ext/autodoc/_legacy_class_based/_documenters.py#L352",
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
    fn setup_native_41dd024928f69e9c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_41DD024928F69E9C,
        GROUP_NAME,
        "count_python_bfetch_s_w_r_41dd024928f69e9c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_41dd024928f69e9c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_41dd024928f69e9c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_41dd024928f69e9c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_41dd024928f69e9c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_41dd024928f69e9c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_41dd024928f69e9c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_41dd024928f69e9c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_41dd024928f69e9c)]
    #[bench::space_run(args = (8usize), setup = setup_native_41dd024928f69e9c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_41dd024928f69e9c)]
    #[bench::alternating(args = (10usize), setup = setup_native_41dd024928f69e9c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_41dd024928f69e9c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_41dd024928f69e9c)]
    fn native_41dd024928f69e9c(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_41dd024928f69e9c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_41dd024928f69e9c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_41DD024928F69E9C,
        GROUP_NAME,
        "count_rust_bfetch_s_w_r_41dd024928f69e9c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_41dd024928f69e9c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_41dd024928f69e9c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_41dd024928f69e9c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_41dd024928f69e9c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_41dd024928f69e9c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_41dd024928f69e9c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_41dd024928f69e9c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_41dd024928f69e9c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_41dd024928f69e9c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_41dd024928f69e9c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_41dd024928f69e9c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_41dd024928f69e9c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_41dd024928f69e9c)]
    fn rust_41dd024928f69e9c(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_41dd024928f69e9c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_41dd024928f69e9c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_41DD024928F69E9C,
        GROUP_NAME,
        "count_rust_bfetch_s_w_r_41dd024928f69e9c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_41dd024928f69e9c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_41dd024928f69e9c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_41dd024928f69e9c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_41dd024928f69e9c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_41dd024928f69e9c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_41dd024928f69e9c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_41dd024928f69e9c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_41dd024928f69e9c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_41dd024928f69e9c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_41dd024928f69e9c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_41dd024928f69e9c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_41dd024928f69e9c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_41dd024928f69e9c)]
    fn reference_41dd024928f69e9c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_41dd024928f69e9c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_78b83a580e677469(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_78B83A580E677469,
        GROUP_NAME,
        "count_python_0x_da_f_8_78b83a580e677469"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_78b83a580e677469)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_78b83a580e677469)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_78b83a580e677469)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_78b83a580e677469)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_78b83a580e677469)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_78b83a580e677469)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_78b83a580e677469)]
    #[bench::zero_run(args = (7usize), setup = setup_native_78b83a580e677469)]
    #[bench::space_run(args = (8usize), setup = setup_native_78b83a580e677469)]
    #[bench::newline_run(args = (9usize), setup = setup_native_78b83a580e677469)]
    #[bench::alternating(args = (10usize), setup = setup_native_78b83a580e677469)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_78b83a580e677469)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_78b83a580e677469)]
    fn native_78b83a580e677469(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_78b83a580e677469"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_78b83a580e677469(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_78B83A580E677469,
        GROUP_NAME,
        "count_rust_0x_da_f_8_78b83a580e677469"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_78b83a580e677469)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_78b83a580e677469)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_78b83a580e677469)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_78b83a580e677469)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_78b83a580e677469)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_78b83a580e677469)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_78b83a580e677469)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_78b83a580e677469)]
    #[bench::space_run(args = (8usize), setup = setup_rust_78b83a580e677469)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_78b83a580e677469)]
    #[bench::alternating(args = (10usize), setup = setup_rust_78b83a580e677469)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_78b83a580e677469)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_78b83a580e677469)]
    fn rust_78b83a580e677469(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_78b83a580e677469"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_78b83a580e677469(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_78B83A580E677469,
        GROUP_NAME,
        "count_rust_0x_da_f_8_78b83a580e677469"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_78b83a580e677469)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_78b83a580e677469)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_78b83a580e677469)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_78b83a580e677469)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_78b83a580e677469)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_78b83a580e677469)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_78b83a580e677469)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_78b83a580e677469)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_78b83a580e677469)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_78b83a580e677469)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_78b83a580e677469)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_78b83a580e677469)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_78b83a580e677469)]
    fn reference_78b83a580e677469(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_78b83a580e677469"
        );
        std::hint::black_box(result)
    }
    fn setup_native_718c5fdb97e988b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_718C5FDB97E988B0,
        GROUP_NAME,
        "count_python_d_2_d_718c5fdb97e988b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_718c5fdb97e988b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_718c5fdb97e988b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_718c5fdb97e988b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_718c5fdb97e988b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_718c5fdb97e988b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_718c5fdb97e988b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_718c5fdb97e988b0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_718c5fdb97e988b0)]
    #[bench::space_run(args = (8usize), setup = setup_native_718c5fdb97e988b0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_718c5fdb97e988b0)]
    #[bench::alternating(args = (10usize), setup = setup_native_718c5fdb97e988b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_718c5fdb97e988b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_718c5fdb97e988b0)]
    fn native_718c5fdb97e988b0(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_718c5fdb97e988b0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_718c5fdb97e988b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_718C5FDB97E988B0, GROUP_NAME, "count_rust_d_2_d_718c5fdb97e988b0")]
    #[bench::empty(args = (0usize), setup = setup_rust_718c5fdb97e988b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_718c5fdb97e988b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_718c5fdb97e988b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_718c5fdb97e988b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_718c5fdb97e988b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_718c5fdb97e988b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_718c5fdb97e988b0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_718c5fdb97e988b0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_718c5fdb97e988b0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_718c5fdb97e988b0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_718c5fdb97e988b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_718c5fdb97e988b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_718c5fdb97e988b0)]
    fn rust_718c5fdb97e988b0(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_718c5fdb97e988b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_718c5fdb97e988b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_718C5FDB97E988B0,
        GROUP_NAME,
        "count_rust_d_2_d_718c5fdb97e988b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_718c5fdb97e988b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_718c5fdb97e988b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_718c5fdb97e988b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_718c5fdb97e988b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_718c5fdb97e988b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_718c5fdb97e988b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_718c5fdb97e988b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_718c5fdb97e988b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_718c5fdb97e988b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_718c5fdb97e988b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_718c5fdb97e988b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_718c5fdb97e988b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_718c5fdb97e988b0)]
    fn reference_718c5fdb97e988b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_718c5fdb97e988b0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e4bacb2a2700f7c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E4BACB2A2700F7C4,
        GROUP_NAME,
        "count_python_a_z_d_e4bacb2a2700f7c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e4bacb2a2700f7c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e4bacb2a2700f7c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e4bacb2a2700f7c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e4bacb2a2700f7c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e4bacb2a2700f7c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e4bacb2a2700f7c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e4bacb2a2700f7c4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e4bacb2a2700f7c4)]
    #[bench::space_run(args = (8usize), setup = setup_native_e4bacb2a2700f7c4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e4bacb2a2700f7c4)]
    #[bench::alternating(args = (10usize), setup = setup_native_e4bacb2a2700f7c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e4bacb2a2700f7c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e4bacb2a2700f7c4)]
    fn native_e4bacb2a2700f7c4(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e4bacb2a2700f7c4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e4bacb2a2700f7c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E4BACB2A2700F7C4, GROUP_NAME, "count_rust_a_z_d_e4bacb2a2700f7c4")]
    #[bench::empty(args = (0usize), setup = setup_rust_e4bacb2a2700f7c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e4bacb2a2700f7c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e4bacb2a2700f7c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e4bacb2a2700f7c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e4bacb2a2700f7c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e4bacb2a2700f7c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e4bacb2a2700f7c4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e4bacb2a2700f7c4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e4bacb2a2700f7c4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e4bacb2a2700f7c4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e4bacb2a2700f7c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e4bacb2a2700f7c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e4bacb2a2700f7c4)]
    fn rust_e4bacb2a2700f7c4(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e4bacb2a2700f7c4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e4bacb2a2700f7c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E4BACB2A2700F7C4,
        GROUP_NAME,
        "count_rust_a_z_d_e4bacb2a2700f7c4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e4bacb2a2700f7c4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e4bacb2a2700f7c4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e4bacb2a2700f7c4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e4bacb2a2700f7c4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e4bacb2a2700f7c4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e4bacb2a2700f7c4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e4bacb2a2700f7c4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e4bacb2a2700f7c4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e4bacb2a2700f7c4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e4bacb2a2700f7c4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e4bacb2a2700f7c4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e4bacb2a2700f7c4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e4bacb2a2700f7c4)]
    fn reference_e4bacb2a2700f7c4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e4bacb2a2700f7c4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ed756dbddc221c81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ED756DBDDC221C81,
        GROUP_NAME,
        "count_python_p_option_s_p_ed756dbddc221c81"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ed756dbddc221c81)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ed756dbddc221c81)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ed756dbddc221c81)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ed756dbddc221c81)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ed756dbddc221c81)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ed756dbddc221c81)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ed756dbddc221c81)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ed756dbddc221c81)]
    #[bench::space_run(args = (8usize), setup = setup_native_ed756dbddc221c81)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ed756dbddc221c81)]
    #[bench::alternating(args = (10usize), setup = setup_native_ed756dbddc221c81)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ed756dbddc221c81)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ed756dbddc221c81)]
    fn native_ed756dbddc221c81(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ed756dbddc221c81"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ed756dbddc221c81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ED756DBDDC221C81,
        GROUP_NAME,
        "count_rust_p_option_s_p_ed756dbddc221c81"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ed756dbddc221c81)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ed756dbddc221c81)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ed756dbddc221c81)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ed756dbddc221c81)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ed756dbddc221c81)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ed756dbddc221c81)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ed756dbddc221c81)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ed756dbddc221c81)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ed756dbddc221c81)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ed756dbddc221c81)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ed756dbddc221c81)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ed756dbddc221c81)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ed756dbddc221c81)]
    fn rust_ed756dbddc221c81(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ed756dbddc221c81"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ed756dbddc221c81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ED756DBDDC221C81,
        GROUP_NAME,
        "count_rust_p_option_s_p_ed756dbddc221c81"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ed756dbddc221c81)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ed756dbddc221c81)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ed756dbddc221c81)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ed756dbddc221c81)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ed756dbddc221c81)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ed756dbddc221c81)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ed756dbddc221c81)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ed756dbddc221c81)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ed756dbddc221c81)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ed756dbddc221c81)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ed756dbddc221c81)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ed756dbddc221c81)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ed756dbddc221c81)]
    fn reference_ed756dbddc221c81(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ed756dbddc221c81"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ac57d21ee6f61413(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AC57D21EE6F61413,
        GROUP_NAME,
        "count_python_img_b_bsrc_ac57d21ee6f61413"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ac57d21ee6f61413)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ac57d21ee6f61413)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ac57d21ee6f61413)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ac57d21ee6f61413)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ac57d21ee6f61413)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ac57d21ee6f61413)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ac57d21ee6f61413)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ac57d21ee6f61413)]
    #[bench::space_run(args = (8usize), setup = setup_native_ac57d21ee6f61413)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ac57d21ee6f61413)]
    #[bench::alternating(args = (10usize), setup = setup_native_ac57d21ee6f61413)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ac57d21ee6f61413)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ac57d21ee6f61413)]
    fn native_ac57d21ee6f61413(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ac57d21ee6f61413"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ac57d21ee6f61413(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AC57D21EE6F61413,
        GROUP_NAME,
        "count_rust_img_b_bsrc_ac57d21ee6f61413"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ac57d21ee6f61413)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ac57d21ee6f61413)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ac57d21ee6f61413)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ac57d21ee6f61413)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ac57d21ee6f61413)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ac57d21ee6f61413)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ac57d21ee6f61413)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ac57d21ee6f61413)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ac57d21ee6f61413)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ac57d21ee6f61413)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ac57d21ee6f61413)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ac57d21ee6f61413)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ac57d21ee6f61413)]
    fn rust_ac57d21ee6f61413(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ac57d21ee6f61413"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ac57d21ee6f61413(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AC57D21EE6F61413,
        GROUP_NAME,
        "count_rust_img_b_bsrc_ac57d21ee6f61413"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ac57d21ee6f61413)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ac57d21ee6f61413)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ac57d21ee6f61413)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ac57d21ee6f61413)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ac57d21ee6f61413)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ac57d21ee6f61413)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ac57d21ee6f61413)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ac57d21ee6f61413)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ac57d21ee6f61413)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ac57d21ee6f61413)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ac57d21ee6f61413)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ac57d21ee6f61413)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ac57d21ee6f61413)]
    fn reference_ac57d21ee6f61413(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ac57d21ee6f61413"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b40ac2f85dcb22ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B40AC2F85DCB22AE,
        GROUP_NAME,
        "count_python_p_name_w_s_b40ac2f85dcb22ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b40ac2f85dcb22ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b40ac2f85dcb22ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b40ac2f85dcb22ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b40ac2f85dcb22ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b40ac2f85dcb22ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b40ac2f85dcb22ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b40ac2f85dcb22ae)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b40ac2f85dcb22ae)]
    #[bench::space_run(args = (8usize), setup = setup_native_b40ac2f85dcb22ae)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b40ac2f85dcb22ae)]
    #[bench::alternating(args = (10usize), setup = setup_native_b40ac2f85dcb22ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b40ac2f85dcb22ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b40ac2f85dcb22ae)]
    fn native_b40ac2f85dcb22ae(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b40ac2f85dcb22ae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b40ac2f85dcb22ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B40AC2F85DCB22AE,
        GROUP_NAME,
        "count_rust_p_name_w_s_b40ac2f85dcb22ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b40ac2f85dcb22ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b40ac2f85dcb22ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b40ac2f85dcb22ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b40ac2f85dcb22ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b40ac2f85dcb22ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b40ac2f85dcb22ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b40ac2f85dcb22ae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b40ac2f85dcb22ae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b40ac2f85dcb22ae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b40ac2f85dcb22ae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b40ac2f85dcb22ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b40ac2f85dcb22ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b40ac2f85dcb22ae)]
    fn rust_b40ac2f85dcb22ae(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b40ac2f85dcb22ae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b40ac2f85dcb22ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B40AC2F85DCB22AE,
        GROUP_NAME,
        "count_rust_p_name_w_s_b40ac2f85dcb22ae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b40ac2f85dcb22ae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b40ac2f85dcb22ae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b40ac2f85dcb22ae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b40ac2f85dcb22ae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b40ac2f85dcb22ae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b40ac2f85dcb22ae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b40ac2f85dcb22ae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b40ac2f85dcb22ae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b40ac2f85dcb22ae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b40ac2f85dcb22ae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b40ac2f85dcb22ae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b40ac2f85dcb22ae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b40ac2f85dcb22ae)]
    fn reference_b40ac2f85dcb22ae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b40ac2f85dcb22ae"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9d4090ad0916b0ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9D4090AD0916B0EE,
        GROUP_NAME,
        "count_python_s_s_bbc_9d4090ad0916b0ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9d4090ad0916b0ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9d4090ad0916b0ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9d4090ad0916b0ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9d4090ad0916b0ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9d4090ad0916b0ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9d4090ad0916b0ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9d4090ad0916b0ee)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9d4090ad0916b0ee)]
    #[bench::space_run(args = (8usize), setup = setup_native_9d4090ad0916b0ee)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9d4090ad0916b0ee)]
    #[bench::alternating(args = (10usize), setup = setup_native_9d4090ad0916b0ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9d4090ad0916b0ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9d4090ad0916b0ee)]
    fn native_9d4090ad0916b0ee(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9d4090ad0916b0ee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9d4090ad0916b0ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9D4090AD0916B0EE,
        GROUP_NAME,
        "count_rust_s_s_bbc_9d4090ad0916b0ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9d4090ad0916b0ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9d4090ad0916b0ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9d4090ad0916b0ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9d4090ad0916b0ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9d4090ad0916b0ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9d4090ad0916b0ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9d4090ad0916b0ee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9d4090ad0916b0ee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9d4090ad0916b0ee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9d4090ad0916b0ee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9d4090ad0916b0ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9d4090ad0916b0ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9d4090ad0916b0ee)]
    fn rust_9d4090ad0916b0ee(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9d4090ad0916b0ee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9d4090ad0916b0ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9D4090AD0916B0EE,
        GROUP_NAME,
        "count_rust_s_s_bbc_9d4090ad0916b0ee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9d4090ad0916b0ee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9d4090ad0916b0ee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9d4090ad0916b0ee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9d4090ad0916b0ee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9d4090ad0916b0ee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9d4090ad0916b0ee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9d4090ad0916b0ee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9d4090ad0916b0ee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9d4090ad0916b0ee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9d4090ad0916b0ee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9d4090ad0916b0ee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9d4090ad0916b0ee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9d4090ad0916b0ee)]
    fn reference_9d4090ad0916b0ee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9d4090ad0916b0ee"
        );
        std::hint::black_box(result)
    }
    fn setup_native_213d6837d3893059(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_213D6837D3893059, GROUP_NAME, "count_python_w_213d6837d3893059")]
    #[bench::empty(args = (0usize), setup = setup_native_213d6837d3893059)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_213d6837d3893059)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_213d6837d3893059)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_213d6837d3893059)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_213d6837d3893059)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_213d6837d3893059)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_213d6837d3893059)]
    #[bench::zero_run(args = (7usize), setup = setup_native_213d6837d3893059)]
    #[bench::space_run(args = (8usize), setup = setup_native_213d6837d3893059)]
    #[bench::newline_run(args = (9usize), setup = setup_native_213d6837d3893059)]
    #[bench::alternating(args = (10usize), setup = setup_native_213d6837d3893059)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_213d6837d3893059)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_213d6837d3893059)]
    fn native_213d6837d3893059(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_213d6837d3893059"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_213d6837d3893059(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_213D6837D3893059, GROUP_NAME, "count_rust_w_213d6837d3893059")]
    #[bench::empty(args = (0usize), setup = setup_rust_213d6837d3893059)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_213d6837d3893059)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_213d6837d3893059)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_213d6837d3893059)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_213d6837d3893059)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_213d6837d3893059)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_213d6837d3893059)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_213d6837d3893059)]
    #[bench::space_run(args = (8usize), setup = setup_rust_213d6837d3893059)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_213d6837d3893059)]
    #[bench::alternating(args = (10usize), setup = setup_rust_213d6837d3893059)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_213d6837d3893059)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_213d6837d3893059)]
    fn rust_213d6837d3893059(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_213d6837d3893059"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_213d6837d3893059(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_213D6837D3893059,
        GROUP_NAME,
        "count_rust_w_213d6837d3893059"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_213d6837d3893059)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_213d6837d3893059)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_213d6837d3893059)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_213d6837d3893059)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_213d6837d3893059)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_213d6837d3893059)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_213d6837d3893059)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_213d6837d3893059)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_213d6837d3893059)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_213d6837d3893059)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_213d6837d3893059)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_213d6837d3893059)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_213d6837d3893059)]
    fn reference_213d6837d3893059(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_213d6837d3893059"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6702241b9501cbe4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_6702241B9501CBE4, GROUP_NAME, "count_python_d_6702241b9501cbe4")]
    #[bench::empty(args = (0usize), setup = setup_native_6702241b9501cbe4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6702241b9501cbe4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6702241b9501cbe4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6702241b9501cbe4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6702241b9501cbe4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6702241b9501cbe4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6702241b9501cbe4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6702241b9501cbe4)]
    #[bench::space_run(args = (8usize), setup = setup_native_6702241b9501cbe4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6702241b9501cbe4)]
    #[bench::alternating(args = (10usize), setup = setup_native_6702241b9501cbe4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6702241b9501cbe4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6702241b9501cbe4)]
    fn native_6702241b9501cbe4(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6702241b9501cbe4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6702241b9501cbe4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6702241B9501CBE4, GROUP_NAME, "count_rust_d_6702241b9501cbe4")]
    #[bench::empty(args = (0usize), setup = setup_rust_6702241b9501cbe4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6702241b9501cbe4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6702241b9501cbe4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6702241b9501cbe4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6702241b9501cbe4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6702241b9501cbe4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6702241b9501cbe4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6702241b9501cbe4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6702241b9501cbe4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6702241b9501cbe4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6702241b9501cbe4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6702241b9501cbe4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6702241b9501cbe4)]
    fn rust_6702241b9501cbe4(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6702241b9501cbe4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6702241b9501cbe4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6702241B9501CBE4,
        GROUP_NAME,
        "count_rust_d_6702241b9501cbe4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6702241b9501cbe4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6702241b9501cbe4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6702241b9501cbe4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6702241b9501cbe4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6702241b9501cbe4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6702241b9501cbe4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6702241b9501cbe4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6702241b9501cbe4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6702241b9501cbe4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6702241b9501cbe4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6702241b9501cbe4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6702241b9501cbe4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6702241b9501cbe4)]
    fn reference_6702241b9501cbe4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6702241b9501cbe4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3ab1d7e0d63c32f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3AB1D7E0D63C32F8,
        GROUP_NAME,
        "count_python_nextval_3ab1d7e0d63c32f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3ab1d7e0d63c32f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3ab1d7e0d63c32f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3ab1d7e0d63c32f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3ab1d7e0d63c32f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3ab1d7e0d63c32f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3ab1d7e0d63c32f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3ab1d7e0d63c32f8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3ab1d7e0d63c32f8)]
    #[bench::space_run(args = (8usize), setup = setup_native_3ab1d7e0d63c32f8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3ab1d7e0d63c32f8)]
    #[bench::alternating(args = (10usize), setup = setup_native_3ab1d7e0d63c32f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3ab1d7e0d63c32f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3ab1d7e0d63c32f8)]
    fn native_3ab1d7e0d63c32f8(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3ab1d7e0d63c32f8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3ab1d7e0d63c32f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3AB1D7E0D63C32F8,
        GROUP_NAME,
        "count_rust_nextval_3ab1d7e0d63c32f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3ab1d7e0d63c32f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3ab1d7e0d63c32f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3ab1d7e0d63c32f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3ab1d7e0d63c32f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3ab1d7e0d63c32f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3ab1d7e0d63c32f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3ab1d7e0d63c32f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3ab1d7e0d63c32f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3ab1d7e0d63c32f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3ab1d7e0d63c32f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3ab1d7e0d63c32f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3ab1d7e0d63c32f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3ab1d7e0d63c32f8)]
    fn rust_3ab1d7e0d63c32f8(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3ab1d7e0d63c32f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3ab1d7e0d63c32f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3AB1D7E0D63C32F8,
        GROUP_NAME,
        "count_rust_nextval_3ab1d7e0d63c32f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3ab1d7e0d63c32f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3ab1d7e0d63c32f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3ab1d7e0d63c32f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3ab1d7e0d63c32f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3ab1d7e0d63c32f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3ab1d7e0d63c32f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3ab1d7e0d63c32f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3ab1d7e0d63c32f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3ab1d7e0d63c32f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3ab1d7e0d63c32f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3ab1d7e0d63c32f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3ab1d7e0d63c32f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3ab1d7e0d63c32f8)]
    fn reference_3ab1d7e0d63c32f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3ab1d7e0d63c32f8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d6612ce04d0ed2a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_D6612CE04D0ED2A1, GROUP_NAME, "count_python_d_d6612ce04d0ed2a1")]
    #[bench::empty(args = (0usize), setup = setup_native_d6612ce04d0ed2a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d6612ce04d0ed2a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d6612ce04d0ed2a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d6612ce04d0ed2a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d6612ce04d0ed2a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d6612ce04d0ed2a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d6612ce04d0ed2a1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d6612ce04d0ed2a1)]
    #[bench::space_run(args = (8usize), setup = setup_native_d6612ce04d0ed2a1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d6612ce04d0ed2a1)]
    #[bench::alternating(args = (10usize), setup = setup_native_d6612ce04d0ed2a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d6612ce04d0ed2a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d6612ce04d0ed2a1)]
    fn native_d6612ce04d0ed2a1(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d6612ce04d0ed2a1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d6612ce04d0ed2a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D6612CE04D0ED2A1, GROUP_NAME, "count_rust_d_d6612ce04d0ed2a1")]
    #[bench::empty(args = (0usize), setup = setup_rust_d6612ce04d0ed2a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d6612ce04d0ed2a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d6612ce04d0ed2a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d6612ce04d0ed2a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d6612ce04d0ed2a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d6612ce04d0ed2a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d6612ce04d0ed2a1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d6612ce04d0ed2a1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d6612ce04d0ed2a1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d6612ce04d0ed2a1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d6612ce04d0ed2a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d6612ce04d0ed2a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d6612ce04d0ed2a1)]
    fn rust_d6612ce04d0ed2a1(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d6612ce04d0ed2a1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d6612ce04d0ed2a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D6612CE04D0ED2A1,
        GROUP_NAME,
        "count_rust_d_d6612ce04d0ed2a1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d6612ce04d0ed2a1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d6612ce04d0ed2a1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d6612ce04d0ed2a1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d6612ce04d0ed2a1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d6612ce04d0ed2a1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d6612ce04d0ed2a1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d6612ce04d0ed2a1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d6612ce04d0ed2a1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d6612ce04d0ed2a1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d6612ce04d0ed2a1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d6612ce04d0ed2a1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d6612ce04d0ed2a1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d6612ce04d0ed2a1)]
    fn reference_d6612ce04d0ed2a1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d6612ce04d0ed2a1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7fd8f33ff4b9252d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7FD8F33FF4B9252D,
        GROUP_NAME,
        "count_python_upload_angel_app_7fd8f33ff4b9252d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7fd8f33ff4b9252d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7fd8f33ff4b9252d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7fd8f33ff4b9252d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7fd8f33ff4b9252d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7fd8f33ff4b9252d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7fd8f33ff4b9252d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7fd8f33ff4b9252d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7fd8f33ff4b9252d)]
    #[bench::space_run(args = (8usize), setup = setup_native_7fd8f33ff4b9252d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7fd8f33ff4b9252d)]
    #[bench::alternating(args = (10usize), setup = setup_native_7fd8f33ff4b9252d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7fd8f33ff4b9252d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7fd8f33ff4b9252d)]
    fn native_7fd8f33ff4b9252d(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7fd8f33ff4b9252d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7fd8f33ff4b9252d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7FD8F33FF4B9252D,
        GROUP_NAME,
        "count_rust_upload_angel_app_7fd8f33ff4b9252d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7fd8f33ff4b9252d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7fd8f33ff4b9252d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7fd8f33ff4b9252d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7fd8f33ff4b9252d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7fd8f33ff4b9252d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7fd8f33ff4b9252d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7fd8f33ff4b9252d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7fd8f33ff4b9252d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7fd8f33ff4b9252d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7fd8f33ff4b9252d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7fd8f33ff4b9252d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7fd8f33ff4b9252d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7fd8f33ff4b9252d)]
    fn rust_7fd8f33ff4b9252d(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7fd8f33ff4b9252d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7fd8f33ff4b9252d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7FD8F33FF4B9252D,
        GROUP_NAME,
        "count_rust_upload_angel_app_7fd8f33ff4b9252d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7fd8f33ff4b9252d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7fd8f33ff4b9252d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7fd8f33ff4b9252d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7fd8f33ff4b9252d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7fd8f33ff4b9252d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7fd8f33ff4b9252d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7fd8f33ff4b9252d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7fd8f33ff4b9252d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7fd8f33ff4b9252d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7fd8f33ff4b9252d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7fd8f33ff4b9252d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7fd8f33ff4b9252d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7fd8f33ff4b9252d)]
    fn reference_7fd8f33ff4b9252d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7fd8f33ff4b9252d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2a8940abe8d9717f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2A8940ABE8D9717F,
        GROUP_NAME,
        "count_python_a_za_z_0_2a8940abe8d9717f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2a8940abe8d9717f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2a8940abe8d9717f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2a8940abe8d9717f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2a8940abe8d9717f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2a8940abe8d9717f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2a8940abe8d9717f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2a8940abe8d9717f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2a8940abe8d9717f)]
    #[bench::space_run(args = (8usize), setup = setup_native_2a8940abe8d9717f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2a8940abe8d9717f)]
    #[bench::alternating(args = (10usize), setup = setup_native_2a8940abe8d9717f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2a8940abe8d9717f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2a8940abe8d9717f)]
    fn native_2a8940abe8d9717f(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2a8940abe8d9717f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2a8940abe8d9717f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2A8940ABE8D9717F,
        GROUP_NAME,
        "count_rust_a_za_z_0_2a8940abe8d9717f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2a8940abe8d9717f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2a8940abe8d9717f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2a8940abe8d9717f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2a8940abe8d9717f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2a8940abe8d9717f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2a8940abe8d9717f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2a8940abe8d9717f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2a8940abe8d9717f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2a8940abe8d9717f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2a8940abe8d9717f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2a8940abe8d9717f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2a8940abe8d9717f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2a8940abe8d9717f)]
    fn rust_2a8940abe8d9717f(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2a8940abe8d9717f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2a8940abe8d9717f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2A8940ABE8D9717F,
        GROUP_NAME,
        "count_rust_a_za_z_0_2a8940abe8d9717f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2a8940abe8d9717f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2a8940abe8d9717f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2a8940abe8d9717f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2a8940abe8d9717f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2a8940abe8d9717f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2a8940abe8d9717f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2a8940abe8d9717f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2a8940abe8d9717f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2a8940abe8d9717f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2a8940abe8d9717f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2a8940abe8d9717f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2a8940abe8d9717f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2a8940abe8d9717f)]
    fn reference_2a8940abe8d9717f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2a8940abe8d9717f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_347699a39be7c808(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_347699A39BE7C808,
        GROUP_NAME,
        "count_python_p_name_a_za_347699a39be7c808"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_347699a39be7c808)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_347699a39be7c808)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_347699a39be7c808)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_347699a39be7c808)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_347699a39be7c808)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_347699a39be7c808)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_347699a39be7c808)]
    #[bench::zero_run(args = (7usize), setup = setup_native_347699a39be7c808)]
    #[bench::space_run(args = (8usize), setup = setup_native_347699a39be7c808)]
    #[bench::newline_run(args = (9usize), setup = setup_native_347699a39be7c808)]
    #[bench::alternating(args = (10usize), setup = setup_native_347699a39be7c808)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_347699a39be7c808)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_347699a39be7c808)]
    fn native_347699a39be7c808(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_347699a39be7c808"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_347699a39be7c808(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_347699A39BE7C808,
        GROUP_NAME,
        "count_rust_p_name_a_za_347699a39be7c808"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_347699a39be7c808)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_347699a39be7c808)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_347699a39be7c808)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_347699a39be7c808)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_347699a39be7c808)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_347699a39be7c808)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_347699a39be7c808)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_347699a39be7c808)]
    #[bench::space_run(args = (8usize), setup = setup_rust_347699a39be7c808)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_347699a39be7c808)]
    #[bench::alternating(args = (10usize), setup = setup_rust_347699a39be7c808)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_347699a39be7c808)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_347699a39be7c808)]
    fn rust_347699a39be7c808(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_347699a39be7c808"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_347699a39be7c808(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_347699A39BE7C808,
        GROUP_NAME,
        "count_rust_p_name_a_za_347699a39be7c808"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_347699a39be7c808)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_347699a39be7c808)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_347699a39be7c808)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_347699a39be7c808)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_347699a39be7c808)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_347699a39be7c808)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_347699a39be7c808)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_347699a39be7c808)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_347699a39be7c808)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_347699a39be7c808)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_347699a39be7c808)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_347699a39be7c808)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_347699a39be7c808)]
    fn reference_347699a39be7c808(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_347699a39be7c808"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e44e2e4aad4f05dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E44E2E4AAD4F05DC,
        GROUP_NAME,
        "count_python_p_name_a_za_e44e2e4aad4f05dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e44e2e4aad4f05dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e44e2e4aad4f05dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e44e2e4aad4f05dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e44e2e4aad4f05dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e44e2e4aad4f05dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e44e2e4aad4f05dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e44e2e4aad4f05dc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e44e2e4aad4f05dc)]
    #[bench::space_run(args = (8usize), setup = setup_native_e44e2e4aad4f05dc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e44e2e4aad4f05dc)]
    #[bench::alternating(args = (10usize), setup = setup_native_e44e2e4aad4f05dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e44e2e4aad4f05dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e44e2e4aad4f05dc)]
    fn native_e44e2e4aad4f05dc(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e44e2e4aad4f05dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e44e2e4aad4f05dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E44E2E4AAD4F05DC,
        GROUP_NAME,
        "count_rust_p_name_a_za_e44e2e4aad4f05dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e44e2e4aad4f05dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e44e2e4aad4f05dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e44e2e4aad4f05dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e44e2e4aad4f05dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e44e2e4aad4f05dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e44e2e4aad4f05dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e44e2e4aad4f05dc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e44e2e4aad4f05dc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e44e2e4aad4f05dc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e44e2e4aad4f05dc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e44e2e4aad4f05dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e44e2e4aad4f05dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e44e2e4aad4f05dc)]
    fn rust_e44e2e4aad4f05dc(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e44e2e4aad4f05dc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e44e2e4aad4f05dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E44E2E4AAD4F05DC,
        GROUP_NAME,
        "count_rust_p_name_a_za_e44e2e4aad4f05dc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e44e2e4aad4f05dc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e44e2e4aad4f05dc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e44e2e4aad4f05dc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e44e2e4aad4f05dc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e44e2e4aad4f05dc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e44e2e4aad4f05dc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e44e2e4aad4f05dc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e44e2e4aad4f05dc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e44e2e4aad4f05dc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e44e2e4aad4f05dc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e44e2e4aad4f05dc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e44e2e4aad4f05dc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e44e2e4aad4f05dc)]
    fn reference_e44e2e4aad4f05dc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e44e2e4aad4f05dc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ecc0358cb51b21de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ECC0358CB51B21DE,
        GROUP_NAME,
        "count_python_p_det_a_za_ecc0358cb51b21de"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ecc0358cb51b21de)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ecc0358cb51b21de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ecc0358cb51b21de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ecc0358cb51b21de)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ecc0358cb51b21de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ecc0358cb51b21de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ecc0358cb51b21de)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ecc0358cb51b21de)]
    #[bench::space_run(args = (8usize), setup = setup_native_ecc0358cb51b21de)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ecc0358cb51b21de)]
    #[bench::alternating(args = (10usize), setup = setup_native_ecc0358cb51b21de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ecc0358cb51b21de)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ecc0358cb51b21de)]
    fn native_ecc0358cb51b21de(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ecc0358cb51b21de"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ecc0358cb51b21de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ECC0358CB51B21DE,
        GROUP_NAME,
        "count_rust_p_det_a_za_ecc0358cb51b21de"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ecc0358cb51b21de)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ecc0358cb51b21de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ecc0358cb51b21de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ecc0358cb51b21de)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ecc0358cb51b21de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ecc0358cb51b21de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ecc0358cb51b21de)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ecc0358cb51b21de)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ecc0358cb51b21de)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ecc0358cb51b21de)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ecc0358cb51b21de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ecc0358cb51b21de)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ecc0358cb51b21de)]
    fn rust_ecc0358cb51b21de(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ecc0358cb51b21de"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ecc0358cb51b21de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ECC0358CB51B21DE,
        GROUP_NAME,
        "count_rust_p_det_a_za_ecc0358cb51b21de"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ecc0358cb51b21de)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ecc0358cb51b21de)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ecc0358cb51b21de)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ecc0358cb51b21de)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ecc0358cb51b21de)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ecc0358cb51b21de)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ecc0358cb51b21de)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ecc0358cb51b21de)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ecc0358cb51b21de)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ecc0358cb51b21de)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ecc0358cb51b21de)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ecc0358cb51b21de)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ecc0358cb51b21de)]
    fn reference_ecc0358cb51b21de(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ecc0358cb51b21de"
        );
        std::hint::black_box(result)
    }
    fn setup_native_524f8f281a6672bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_524F8F281A6672BB,
        GROUP_NAME,
        "count_python_s_s_524f8f281a6672bb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_524f8f281a6672bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_524f8f281a6672bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_524f8f281a6672bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_524f8f281a6672bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_524f8f281a6672bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_524f8f281a6672bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_524f8f281a6672bb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_524f8f281a6672bb)]
    #[bench::space_run(args = (8usize), setup = setup_native_524f8f281a6672bb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_524f8f281a6672bb)]
    #[bench::alternating(args = (10usize), setup = setup_native_524f8f281a6672bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_524f8f281a6672bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_524f8f281a6672bb)]
    fn native_524f8f281a6672bb(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_524f8f281a6672bb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_524f8f281a6672bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_524F8F281A6672BB, GROUP_NAME, "count_rust_s_s_524f8f281a6672bb")]
    #[bench::empty(args = (0usize), setup = setup_rust_524f8f281a6672bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_524f8f281a6672bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_524f8f281a6672bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_524f8f281a6672bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_524f8f281a6672bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_524f8f281a6672bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_524f8f281a6672bb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_524f8f281a6672bb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_524f8f281a6672bb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_524f8f281a6672bb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_524f8f281a6672bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_524f8f281a6672bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_524f8f281a6672bb)]
    fn rust_524f8f281a6672bb(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_524f8f281a6672bb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_524f8f281a6672bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_524F8F281A6672BB,
        GROUP_NAME,
        "count_rust_s_s_524f8f281a6672bb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_524f8f281a6672bb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_524f8f281a6672bb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_524f8f281a6672bb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_524f8f281a6672bb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_524f8f281a6672bb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_524f8f281a6672bb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_524f8f281a6672bb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_524f8f281a6672bb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_524f8f281a6672bb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_524f8f281a6672bb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_524f8f281a6672bb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_524f8f281a6672bb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_524f8f281a6672bb)]
    fn reference_524f8f281a6672bb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_524f8f281a6672bb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c92877ffc79cf2d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_C92877FFC79CF2D5, GROUP_NAME, "count_python_n_c92877ffc79cf2d5")]
    #[bench::empty(args = (0usize), setup = setup_native_c92877ffc79cf2d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c92877ffc79cf2d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c92877ffc79cf2d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c92877ffc79cf2d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c92877ffc79cf2d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c92877ffc79cf2d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c92877ffc79cf2d5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c92877ffc79cf2d5)]
    #[bench::space_run(args = (8usize), setup = setup_native_c92877ffc79cf2d5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c92877ffc79cf2d5)]
    #[bench::alternating(args = (10usize), setup = setup_native_c92877ffc79cf2d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c92877ffc79cf2d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c92877ffc79cf2d5)]
    fn native_c92877ffc79cf2d5(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c92877ffc79cf2d5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c92877ffc79cf2d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C92877FFC79CF2D5, GROUP_NAME, "count_rust_n_c92877ffc79cf2d5")]
    #[bench::empty(args = (0usize), setup = setup_rust_c92877ffc79cf2d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c92877ffc79cf2d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c92877ffc79cf2d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c92877ffc79cf2d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c92877ffc79cf2d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c92877ffc79cf2d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c92877ffc79cf2d5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c92877ffc79cf2d5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c92877ffc79cf2d5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c92877ffc79cf2d5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c92877ffc79cf2d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c92877ffc79cf2d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c92877ffc79cf2d5)]
    fn rust_c92877ffc79cf2d5(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c92877ffc79cf2d5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c92877ffc79cf2d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C92877FFC79CF2D5,
        GROUP_NAME,
        "count_rust_n_c92877ffc79cf2d5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c92877ffc79cf2d5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c92877ffc79cf2d5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c92877ffc79cf2d5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c92877ffc79cf2d5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c92877ffc79cf2d5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c92877ffc79cf2d5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c92877ffc79cf2d5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c92877ffc79cf2d5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c92877ffc79cf2d5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c92877ffc79cf2d5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c92877ffc79cf2d5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c92877ffc79cf2d5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c92877ffc79cf2d5)]
    fn reference_c92877ffc79cf2d5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c92877ffc79cf2d5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_28af5d88b91d70df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_28AF5D88B91D70DF,
        GROUP_NAME,
        "count_python_zip_ansible_modules_py_28af5d88b91d70df"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_28af5d88b91d70df)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_28af5d88b91d70df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_28af5d88b91d70df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_28af5d88b91d70df)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_28af5d88b91d70df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_28af5d88b91d70df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_28af5d88b91d70df)]
    #[bench::zero_run(args = (7usize), setup = setup_native_28af5d88b91d70df)]
    #[bench::space_run(args = (8usize), setup = setup_native_28af5d88b91d70df)]
    #[bench::newline_run(args = (9usize), setup = setup_native_28af5d88b91d70df)]
    #[bench::alternating(args = (10usize), setup = setup_native_28af5d88b91d70df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_28af5d88b91d70df)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_28af5d88b91d70df)]
    fn native_28af5d88b91d70df(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_28af5d88b91d70df"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_28af5d88b91d70df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_28AF5D88B91D70DF,
        GROUP_NAME,
        "count_rust_zip_ansible_modules_py_28af5d88b91d70df"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_28af5d88b91d70df)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_28af5d88b91d70df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_28af5d88b91d70df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_28af5d88b91d70df)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_28af5d88b91d70df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_28af5d88b91d70df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_28af5d88b91d70df)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_28af5d88b91d70df)]
    #[bench::space_run(args = (8usize), setup = setup_rust_28af5d88b91d70df)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_28af5d88b91d70df)]
    #[bench::alternating(args = (10usize), setup = setup_rust_28af5d88b91d70df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_28af5d88b91d70df)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_28af5d88b91d70df)]
    fn rust_28af5d88b91d70df(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_28af5d88b91d70df"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_28af5d88b91d70df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_28AF5D88B91D70DF,
        GROUP_NAME,
        "count_rust_zip_ansible_modules_py_28af5d88b91d70df"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_28af5d88b91d70df)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_28af5d88b91d70df)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_28af5d88b91d70df)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_28af5d88b91d70df)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_28af5d88b91d70df)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_28af5d88b91d70df)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_28af5d88b91d70df)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_28af5d88b91d70df)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_28af5d88b91d70df)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_28af5d88b91d70df)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_28af5d88b91d70df)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_28af5d88b91d70df)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_28af5d88b91d70df)]
    fn reference_28af5d88b91d70df(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_28af5d88b91d70df"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a2149cf9d09934e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A2149CF9D09934E4,
        GROUP_NAME,
        "count_python_a_z_a2149cf9d09934e4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a2149cf9d09934e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a2149cf9d09934e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a2149cf9d09934e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a2149cf9d09934e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a2149cf9d09934e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a2149cf9d09934e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a2149cf9d09934e4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a2149cf9d09934e4)]
    #[bench::space_run(args = (8usize), setup = setup_native_a2149cf9d09934e4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a2149cf9d09934e4)]
    #[bench::alternating(args = (10usize), setup = setup_native_a2149cf9d09934e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a2149cf9d09934e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a2149cf9d09934e4)]
    fn native_a2149cf9d09934e4(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a2149cf9d09934e4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a2149cf9d09934e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A2149CF9D09934E4, GROUP_NAME, "count_rust_a_z_a2149cf9d09934e4")]
    #[bench::empty(args = (0usize), setup = setup_rust_a2149cf9d09934e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a2149cf9d09934e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a2149cf9d09934e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a2149cf9d09934e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a2149cf9d09934e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a2149cf9d09934e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a2149cf9d09934e4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a2149cf9d09934e4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a2149cf9d09934e4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a2149cf9d09934e4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a2149cf9d09934e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a2149cf9d09934e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a2149cf9d09934e4)]
    fn rust_a2149cf9d09934e4(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a2149cf9d09934e4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a2149cf9d09934e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A2149CF9D09934E4,
        GROUP_NAME,
        "count_rust_a_z_a2149cf9d09934e4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a2149cf9d09934e4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a2149cf9d09934e4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a2149cf9d09934e4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a2149cf9d09934e4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a2149cf9d09934e4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a2149cf9d09934e4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a2149cf9d09934e4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a2149cf9d09934e4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a2149cf9d09934e4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a2149cf9d09934e4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a2149cf9d09934e4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a2149cf9d09934e4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a2149cf9d09934e4)]
    fn reference_a2149cf9d09934e4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a2149cf9d09934e4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5ff0da95c8dae5fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5FF0DA95C8DAE5FC,
        GROUP_NAME,
        "count_python_pattern_5ff0da95c8dae5fc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5ff0da95c8dae5fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5ff0da95c8dae5fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5ff0da95c8dae5fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5ff0da95c8dae5fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5ff0da95c8dae5fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5ff0da95c8dae5fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5ff0da95c8dae5fc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5ff0da95c8dae5fc)]
    #[bench::space_run(args = (8usize), setup = setup_native_5ff0da95c8dae5fc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5ff0da95c8dae5fc)]
    #[bench::alternating(args = (10usize), setup = setup_native_5ff0da95c8dae5fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5ff0da95c8dae5fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5ff0da95c8dae5fc)]
    fn native_5ff0da95c8dae5fc(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5ff0da95c8dae5fc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5ff0da95c8dae5fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5FF0DA95C8DAE5FC,
        GROUP_NAME,
        "count_rust_pattern_5ff0da95c8dae5fc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5ff0da95c8dae5fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5ff0da95c8dae5fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5ff0da95c8dae5fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5ff0da95c8dae5fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5ff0da95c8dae5fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5ff0da95c8dae5fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5ff0da95c8dae5fc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5ff0da95c8dae5fc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5ff0da95c8dae5fc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5ff0da95c8dae5fc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5ff0da95c8dae5fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5ff0da95c8dae5fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5ff0da95c8dae5fc)]
    fn rust_5ff0da95c8dae5fc(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5ff0da95c8dae5fc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5ff0da95c8dae5fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5FF0DA95C8DAE5FC,
        GROUP_NAME,
        "count_rust_pattern_5ff0da95c8dae5fc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5ff0da95c8dae5fc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5ff0da95c8dae5fc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5ff0da95c8dae5fc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5ff0da95c8dae5fc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5ff0da95c8dae5fc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5ff0da95c8dae5fc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5ff0da95c8dae5fc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5ff0da95c8dae5fc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5ff0da95c8dae5fc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5ff0da95c8dae5fc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5ff0da95c8dae5fc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5ff0da95c8dae5fc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5ff0da95c8dae5fc)]
    fn reference_5ff0da95c8dae5fc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5ff0da95c8dae5fc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b0c4f8ff3acbfe50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B0C4F8FF3ACBFE50,
        GROUP_NAME,
        "count_python_d_d_s_s_b0c4f8ff3acbfe50"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b0c4f8ff3acbfe50)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b0c4f8ff3acbfe50)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b0c4f8ff3acbfe50)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b0c4f8ff3acbfe50)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b0c4f8ff3acbfe50)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b0c4f8ff3acbfe50)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b0c4f8ff3acbfe50)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b0c4f8ff3acbfe50)]
    #[bench::space_run(args = (8usize), setup = setup_native_b0c4f8ff3acbfe50)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b0c4f8ff3acbfe50)]
    #[bench::alternating(args = (10usize), setup = setup_native_b0c4f8ff3acbfe50)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b0c4f8ff3acbfe50)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b0c4f8ff3acbfe50)]
    fn native_b0c4f8ff3acbfe50(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b0c4f8ff3acbfe50"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b0c4f8ff3acbfe50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B0C4F8FF3ACBFE50,
        GROUP_NAME,
        "count_rust_d_d_s_s_b0c4f8ff3acbfe50"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b0c4f8ff3acbfe50)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b0c4f8ff3acbfe50)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b0c4f8ff3acbfe50)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b0c4f8ff3acbfe50)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b0c4f8ff3acbfe50)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b0c4f8ff3acbfe50)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b0c4f8ff3acbfe50)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b0c4f8ff3acbfe50)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b0c4f8ff3acbfe50)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b0c4f8ff3acbfe50)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b0c4f8ff3acbfe50)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b0c4f8ff3acbfe50)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b0c4f8ff3acbfe50)]
    fn rust_b0c4f8ff3acbfe50(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b0c4f8ff3acbfe50"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b0c4f8ff3acbfe50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B0C4F8FF3ACBFE50,
        GROUP_NAME,
        "count_rust_d_d_s_s_b0c4f8ff3acbfe50"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b0c4f8ff3acbfe50)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b0c4f8ff3acbfe50)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b0c4f8ff3acbfe50)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b0c4f8ff3acbfe50)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b0c4f8ff3acbfe50)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b0c4f8ff3acbfe50)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b0c4f8ff3acbfe50)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b0c4f8ff3acbfe50)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b0c4f8ff3acbfe50)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b0c4f8ff3acbfe50)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b0c4f8ff3acbfe50)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b0c4f8ff3acbfe50)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b0c4f8ff3acbfe50)]
    fn reference_b0c4f8ff3acbfe50(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b0c4f8ff3acbfe50"
        );
        std::hint::black_box(result)
    }
    fn setup_native_77077a620080f814(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_77077A620080F814, GROUP_NAME, "count_python_n_77077a620080f814")]
    #[bench::empty(args = (0usize), setup = setup_native_77077a620080f814)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_77077a620080f814)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_77077a620080f814)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_77077a620080f814)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_77077a620080f814)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_77077a620080f814)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_77077a620080f814)]
    #[bench::zero_run(args = (7usize), setup = setup_native_77077a620080f814)]
    #[bench::space_run(args = (8usize), setup = setup_native_77077a620080f814)]
    #[bench::newline_run(args = (9usize), setup = setup_native_77077a620080f814)]
    #[bench::alternating(args = (10usize), setup = setup_native_77077a620080f814)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_77077a620080f814)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_77077a620080f814)]
    fn native_77077a620080f814(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_77077a620080f814"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_77077a620080f814(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_77077A620080F814, GROUP_NAME, "count_rust_n_77077a620080f814")]
    #[bench::empty(args = (0usize), setup = setup_rust_77077a620080f814)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_77077a620080f814)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_77077a620080f814)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_77077a620080f814)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_77077a620080f814)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_77077a620080f814)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_77077a620080f814)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_77077a620080f814)]
    #[bench::space_run(args = (8usize), setup = setup_rust_77077a620080f814)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_77077a620080f814)]
    #[bench::alternating(args = (10usize), setup = setup_rust_77077a620080f814)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_77077a620080f814)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_77077a620080f814)]
    fn rust_77077a620080f814(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_77077a620080f814"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_77077a620080f814(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_77077A620080F814,
        GROUP_NAME,
        "count_rust_n_77077a620080f814"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_77077a620080f814)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_77077a620080f814)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_77077a620080f814)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_77077a620080f814)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_77077a620080f814)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_77077a620080f814)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_77077a620080f814)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_77077a620080f814)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_77077a620080f814)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_77077a620080f814)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_77077a620080f814)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_77077a620080f814)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_77077a620080f814)]
    fn reference_77077a620080f814(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_77077a620080f814"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0bc40a11652e1339(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_0BC40A11652E1339, GROUP_NAME, "count_python_d_0bc40a11652e1339")]
    #[bench::empty(args = (0usize), setup = setup_native_0bc40a11652e1339)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0bc40a11652e1339)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0bc40a11652e1339)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0bc40a11652e1339)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0bc40a11652e1339)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0bc40a11652e1339)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0bc40a11652e1339)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0bc40a11652e1339)]
    #[bench::space_run(args = (8usize), setup = setup_native_0bc40a11652e1339)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0bc40a11652e1339)]
    #[bench::alternating(args = (10usize), setup = setup_native_0bc40a11652e1339)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0bc40a11652e1339)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0bc40a11652e1339)]
    fn native_0bc40a11652e1339(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0bc40a11652e1339"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0bc40a11652e1339(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0BC40A11652E1339, GROUP_NAME, "count_rust_d_0bc40a11652e1339")]
    #[bench::empty(args = (0usize), setup = setup_rust_0bc40a11652e1339)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0bc40a11652e1339)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0bc40a11652e1339)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0bc40a11652e1339)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0bc40a11652e1339)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0bc40a11652e1339)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0bc40a11652e1339)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0bc40a11652e1339)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0bc40a11652e1339)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0bc40a11652e1339)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0bc40a11652e1339)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0bc40a11652e1339)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0bc40a11652e1339)]
    fn rust_0bc40a11652e1339(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0bc40a11652e1339"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0bc40a11652e1339(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0BC40A11652E1339,
        GROUP_NAME,
        "count_rust_d_0bc40a11652e1339"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0bc40a11652e1339)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0bc40a11652e1339)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0bc40a11652e1339)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0bc40a11652e1339)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0bc40a11652e1339)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0bc40a11652e1339)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0bc40a11652e1339)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0bc40a11652e1339)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0bc40a11652e1339)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0bc40a11652e1339)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0bc40a11652e1339)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0bc40a11652e1339)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0bc40a11652e1339)]
    fn reference_0bc40a11652e1339(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0bc40a11652e1339"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d6c11268b44f396e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D6C11268B44F396E,
        GROUP_NAME,
        "count_python_p_bucket_arn_aws_d6c11268b44f396e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d6c11268b44f396e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d6c11268b44f396e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d6c11268b44f396e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d6c11268b44f396e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d6c11268b44f396e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d6c11268b44f396e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d6c11268b44f396e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d6c11268b44f396e)]
    #[bench::space_run(args = (8usize), setup = setup_native_d6c11268b44f396e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d6c11268b44f396e)]
    #[bench::alternating(args = (10usize), setup = setup_native_d6c11268b44f396e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d6c11268b44f396e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d6c11268b44f396e)]
    fn native_d6c11268b44f396e(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d6c11268b44f396e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d6c11268b44f396e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D6C11268B44F396E,
        GROUP_NAME,
        "count_rust_p_bucket_arn_aws_d6c11268b44f396e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d6c11268b44f396e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d6c11268b44f396e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d6c11268b44f396e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d6c11268b44f396e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d6c11268b44f396e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d6c11268b44f396e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d6c11268b44f396e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d6c11268b44f396e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d6c11268b44f396e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d6c11268b44f396e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d6c11268b44f396e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d6c11268b44f396e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d6c11268b44f396e)]
    fn rust_d6c11268b44f396e(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d6c11268b44f396e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d6c11268b44f396e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D6C11268B44F396E,
        GROUP_NAME,
        "count_rust_p_bucket_arn_aws_d6c11268b44f396e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d6c11268b44f396e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d6c11268b44f396e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d6c11268b44f396e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d6c11268b44f396e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d6c11268b44f396e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d6c11268b44f396e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d6c11268b44f396e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d6c11268b44f396e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d6c11268b44f396e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d6c11268b44f396e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d6c11268b44f396e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d6c11268b44f396e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d6c11268b44f396e)]
    fn reference_d6c11268b44f396e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d6c11268b44f396e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b78b213802242c33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B78B213802242C33,
        GROUP_NAME,
        "count_python_p_bucket_arn_aws_b78b213802242c33"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b78b213802242c33)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b78b213802242c33)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b78b213802242c33)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b78b213802242c33)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b78b213802242c33)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b78b213802242c33)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b78b213802242c33)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b78b213802242c33)]
    #[bench::space_run(args = (8usize), setup = setup_native_b78b213802242c33)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b78b213802242c33)]
    #[bench::alternating(args = (10usize), setup = setup_native_b78b213802242c33)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b78b213802242c33)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b78b213802242c33)]
    fn native_b78b213802242c33(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b78b213802242c33"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b78b213802242c33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B78B213802242C33,
        GROUP_NAME,
        "count_rust_p_bucket_arn_aws_b78b213802242c33"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b78b213802242c33)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b78b213802242c33)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b78b213802242c33)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b78b213802242c33)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b78b213802242c33)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b78b213802242c33)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b78b213802242c33)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b78b213802242c33)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b78b213802242c33)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b78b213802242c33)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b78b213802242c33)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b78b213802242c33)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b78b213802242c33)]
    fn rust_b78b213802242c33(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b78b213802242c33"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b78b213802242c33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B78B213802242C33,
        GROUP_NAME,
        "count_rust_p_bucket_arn_aws_b78b213802242c33"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b78b213802242c33)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b78b213802242c33)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b78b213802242c33)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b78b213802242c33)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b78b213802242c33)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b78b213802242c33)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b78b213802242c33)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b78b213802242c33)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b78b213802242c33)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b78b213802242c33)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b78b213802242c33)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b78b213802242c33)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b78b213802242c33)]
    fn reference_b78b213802242c33(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b78b213802242c33"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dcd6f53efef884ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DCD6F53EFEF884FF,
        GROUP_NAME,
        "count_python_p_bucket_arn_aws_dcd6f53efef884ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dcd6f53efef884ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dcd6f53efef884ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dcd6f53efef884ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dcd6f53efef884ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dcd6f53efef884ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dcd6f53efef884ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dcd6f53efef884ff)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dcd6f53efef884ff)]
    #[bench::space_run(args = (8usize), setup = setup_native_dcd6f53efef884ff)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dcd6f53efef884ff)]
    #[bench::alternating(args = (10usize), setup = setup_native_dcd6f53efef884ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dcd6f53efef884ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dcd6f53efef884ff)]
    fn native_dcd6f53efef884ff(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dcd6f53efef884ff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dcd6f53efef884ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DCD6F53EFEF884FF,
        GROUP_NAME,
        "count_rust_p_bucket_arn_aws_dcd6f53efef884ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dcd6f53efef884ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dcd6f53efef884ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dcd6f53efef884ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dcd6f53efef884ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dcd6f53efef884ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dcd6f53efef884ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dcd6f53efef884ff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dcd6f53efef884ff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dcd6f53efef884ff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dcd6f53efef884ff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dcd6f53efef884ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dcd6f53efef884ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dcd6f53efef884ff)]
    fn rust_dcd6f53efef884ff(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dcd6f53efef884ff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dcd6f53efef884ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DCD6F53EFEF884FF,
        GROUP_NAME,
        "count_rust_p_bucket_arn_aws_dcd6f53efef884ff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dcd6f53efef884ff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dcd6f53efef884ff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dcd6f53efef884ff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dcd6f53efef884ff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dcd6f53efef884ff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dcd6f53efef884ff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dcd6f53efef884ff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dcd6f53efef884ff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dcd6f53efef884ff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dcd6f53efef884ff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dcd6f53efef884ff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dcd6f53efef884ff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dcd6f53efef884ff)]
    fn reference_dcd6f53efef884ff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dcd6f53efef884ff"
        );
        std::hint::black_box(result)
    }
    fn setup_native_083dc1a82518d950(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_083DC1A82518D950,
        GROUP_NAME,
        "count_python_p_bucket_arn_aws_083dc1a82518d950"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_083dc1a82518d950)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_083dc1a82518d950)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_083dc1a82518d950)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_083dc1a82518d950)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_083dc1a82518d950)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_083dc1a82518d950)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_083dc1a82518d950)]
    #[bench::zero_run(args = (7usize), setup = setup_native_083dc1a82518d950)]
    #[bench::space_run(args = (8usize), setup = setup_native_083dc1a82518d950)]
    #[bench::newline_run(args = (9usize), setup = setup_native_083dc1a82518d950)]
    #[bench::alternating(args = (10usize), setup = setup_native_083dc1a82518d950)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_083dc1a82518d950)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_083dc1a82518d950)]
    fn native_083dc1a82518d950(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_083dc1a82518d950"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_083dc1a82518d950(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_083DC1A82518D950,
        GROUP_NAME,
        "count_rust_p_bucket_arn_aws_083dc1a82518d950"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_083dc1a82518d950)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_083dc1a82518d950)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_083dc1a82518d950)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_083dc1a82518d950)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_083dc1a82518d950)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_083dc1a82518d950)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_083dc1a82518d950)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_083dc1a82518d950)]
    #[bench::space_run(args = (8usize), setup = setup_rust_083dc1a82518d950)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_083dc1a82518d950)]
    #[bench::alternating(args = (10usize), setup = setup_rust_083dc1a82518d950)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_083dc1a82518d950)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_083dc1a82518d950)]
    fn rust_083dc1a82518d950(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_083dc1a82518d950"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_083dc1a82518d950(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_083DC1A82518D950,
        GROUP_NAME,
        "count_rust_p_bucket_arn_aws_083dc1a82518d950"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_083dc1a82518d950)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_083dc1a82518d950)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_083dc1a82518d950)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_083dc1a82518d950)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_083dc1a82518d950)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_083dc1a82518d950)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_083dc1a82518d950)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_083dc1a82518d950)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_083dc1a82518d950)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_083dc1a82518d950)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_083dc1a82518d950)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_083dc1a82518d950)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_083dc1a82518d950)]
    fn reference_083dc1a82518d950(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_083dc1a82518d950"
        );
        std::hint::black_box(result)
    }
    fn setup_native_63946bc781c8da45(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_63946BC781C8DA45,
        GROUP_NAME,
        "count_python_p_url_rtmp_p_63946bc781c8da45"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_63946bc781c8da45)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_63946bc781c8da45)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_63946bc781c8da45)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_63946bc781c8da45)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_63946bc781c8da45)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_63946bc781c8da45)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_63946bc781c8da45)]
    #[bench::zero_run(args = (7usize), setup = setup_native_63946bc781c8da45)]
    #[bench::space_run(args = (8usize), setup = setup_native_63946bc781c8da45)]
    #[bench::newline_run(args = (9usize), setup = setup_native_63946bc781c8da45)]
    #[bench::alternating(args = (10usize), setup = setup_native_63946bc781c8da45)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_63946bc781c8da45)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_63946bc781c8da45)]
    fn native_63946bc781c8da45(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_63946bc781c8da45"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_63946bc781c8da45(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_63946BC781C8DA45,
        GROUP_NAME,
        "count_rust_p_url_rtmp_p_63946bc781c8da45"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_63946bc781c8da45)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_63946bc781c8da45)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_63946bc781c8da45)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_63946bc781c8da45)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_63946bc781c8da45)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_63946bc781c8da45)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_63946bc781c8da45)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_63946bc781c8da45)]
    #[bench::space_run(args = (8usize), setup = setup_rust_63946bc781c8da45)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_63946bc781c8da45)]
    #[bench::alternating(args = (10usize), setup = setup_rust_63946bc781c8da45)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_63946bc781c8da45)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_63946bc781c8da45)]
    fn rust_63946bc781c8da45(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_63946bc781c8da45"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_63946bc781c8da45(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_63946BC781C8DA45,
        GROUP_NAME,
        "count_rust_p_url_rtmp_p_63946bc781c8da45"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_63946bc781c8da45)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_63946bc781c8da45)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_63946bc781c8da45)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_63946bc781c8da45)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_63946bc781c8da45)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_63946bc781c8da45)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_63946bc781c8da45)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_63946bc781c8da45)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_63946bc781c8da45)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_63946bc781c8da45)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_63946bc781c8da45)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_63946bc781c8da45)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_63946bc781c8da45)]
    fn reference_63946bc781c8da45(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_63946bc781c8da45"
        );
        std::hint::black_box(result)
    }
    fn setup_native_376609092aa2c718(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_376609092AA2C718, GROUP_NAME, "count_python_s_376609092aa2c718")]
    #[bench::empty(args = (0usize), setup = setup_native_376609092aa2c718)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_376609092aa2c718)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_376609092aa2c718)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_376609092aa2c718)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_376609092aa2c718)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_376609092aa2c718)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_376609092aa2c718)]
    #[bench::zero_run(args = (7usize), setup = setup_native_376609092aa2c718)]
    #[bench::space_run(args = (8usize), setup = setup_native_376609092aa2c718)]
    #[bench::newline_run(args = (9usize), setup = setup_native_376609092aa2c718)]
    #[bench::alternating(args = (10usize), setup = setup_native_376609092aa2c718)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_376609092aa2c718)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_376609092aa2c718)]
    fn native_376609092aa2c718(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_376609092aa2c718"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_376609092aa2c718(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_376609092AA2C718, GROUP_NAME, "count_rust_s_376609092aa2c718")]
    #[bench::empty(args = (0usize), setup = setup_rust_376609092aa2c718)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_376609092aa2c718)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_376609092aa2c718)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_376609092aa2c718)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_376609092aa2c718)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_376609092aa2c718)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_376609092aa2c718)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_376609092aa2c718)]
    #[bench::space_run(args = (8usize), setup = setup_rust_376609092aa2c718)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_376609092aa2c718)]
    #[bench::alternating(args = (10usize), setup = setup_rust_376609092aa2c718)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_376609092aa2c718)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_376609092aa2c718)]
    fn rust_376609092aa2c718(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_376609092aa2c718"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_376609092aa2c718(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_376609092AA2C718,
        GROUP_NAME,
        "count_rust_s_376609092aa2c718"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_376609092aa2c718)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_376609092aa2c718)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_376609092aa2c718)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_376609092aa2c718)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_376609092aa2c718)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_376609092aa2c718)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_376609092aa2c718)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_376609092aa2c718)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_376609092aa2c718)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_376609092aa2c718)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_376609092aa2c718)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_376609092aa2c718)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_376609092aa2c718)]
    fn reference_376609092aa2c718(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_376609092aa2c718"
        );
        std::hint::black_box(result)
    }
    fn setup_native_141c2f7cedaf4f43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_141C2F7CEDAF4F43,
        GROUP_NAME,
        "count_python_s_s_141c2f7cedaf4f43"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_141c2f7cedaf4f43)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_141c2f7cedaf4f43)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_141c2f7cedaf4f43)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_141c2f7cedaf4f43)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_141c2f7cedaf4f43)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_141c2f7cedaf4f43)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_141c2f7cedaf4f43)]
    #[bench::zero_run(args = (7usize), setup = setup_native_141c2f7cedaf4f43)]
    #[bench::space_run(args = (8usize), setup = setup_native_141c2f7cedaf4f43)]
    #[bench::newline_run(args = (9usize), setup = setup_native_141c2f7cedaf4f43)]
    #[bench::alternating(args = (10usize), setup = setup_native_141c2f7cedaf4f43)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_141c2f7cedaf4f43)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_141c2f7cedaf4f43)]
    fn native_141c2f7cedaf4f43(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_141c2f7cedaf4f43"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_141c2f7cedaf4f43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_141C2F7CEDAF4F43, GROUP_NAME, "count_rust_s_s_141c2f7cedaf4f43")]
    #[bench::empty(args = (0usize), setup = setup_rust_141c2f7cedaf4f43)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_141c2f7cedaf4f43)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_141c2f7cedaf4f43)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_141c2f7cedaf4f43)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_141c2f7cedaf4f43)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_141c2f7cedaf4f43)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_141c2f7cedaf4f43)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_141c2f7cedaf4f43)]
    #[bench::space_run(args = (8usize), setup = setup_rust_141c2f7cedaf4f43)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_141c2f7cedaf4f43)]
    #[bench::alternating(args = (10usize), setup = setup_rust_141c2f7cedaf4f43)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_141c2f7cedaf4f43)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_141c2f7cedaf4f43)]
    fn rust_141c2f7cedaf4f43(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_141c2f7cedaf4f43"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_141c2f7cedaf4f43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_141C2F7CEDAF4F43,
        GROUP_NAME,
        "count_rust_s_s_141c2f7cedaf4f43"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_141c2f7cedaf4f43)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_141c2f7cedaf4f43)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_141c2f7cedaf4f43)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_141c2f7cedaf4f43)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_141c2f7cedaf4f43)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_141c2f7cedaf4f43)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_141c2f7cedaf4f43)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_141c2f7cedaf4f43)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_141c2f7cedaf4f43)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_141c2f7cedaf4f43)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_141c2f7cedaf4f43)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_141c2f7cedaf4f43)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_141c2f7cedaf4f43)]
    fn reference_141c2f7cedaf4f43(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_141c2f7cedaf4f43"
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
                criterion::BenchmarkId::new(NATIVE_41DD024928F69E9C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_41dd024928f69e9c(regime);
                    bencher.iter(|| native_41dd024928f69e9c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_41DD024928F69E9C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_41dd024928f69e9c(regime);
                    bencher.iter(|| rust_41dd024928f69e9c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_41DD024928F69E9C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_41dd024928f69e9c(regime);
                    bencher.iter(|| reference_41dd024928f69e9c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_78B83A580E677469.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_78b83a580e677469(regime);
                    bencher.iter(|| native_78b83a580e677469(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_78B83A580E677469.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_78b83a580e677469(regime);
                    bencher.iter(|| rust_78b83a580e677469(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_78B83A580E677469.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_78b83a580e677469(regime);
                    bencher.iter(|| reference_78b83a580e677469(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_718C5FDB97E988B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_718c5fdb97e988b0(regime);
                    bencher.iter(|| native_718c5fdb97e988b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_718C5FDB97E988B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_718c5fdb97e988b0(regime);
                    bencher.iter(|| rust_718c5fdb97e988b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_718C5FDB97E988B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_718c5fdb97e988b0(regime);
                    bencher.iter(|| reference_718c5fdb97e988b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E4BACB2A2700F7C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e4bacb2a2700f7c4(regime);
                    bencher.iter(|| native_e4bacb2a2700f7c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E4BACB2A2700F7C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e4bacb2a2700f7c4(regime);
                    bencher.iter(|| rust_e4bacb2a2700f7c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E4BACB2A2700F7C4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e4bacb2a2700f7c4(regime);
                    bencher.iter(|| reference_e4bacb2a2700f7c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ED756DBDDC221C81.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ed756dbddc221c81(regime);
                    bencher.iter(|| native_ed756dbddc221c81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ED756DBDDC221C81.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ed756dbddc221c81(regime);
                    bencher.iter(|| rust_ed756dbddc221c81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ED756DBDDC221C81.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ed756dbddc221c81(regime);
                    bencher.iter(|| reference_ed756dbddc221c81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AC57D21EE6F61413.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ac57d21ee6f61413(regime);
                    bencher.iter(|| native_ac57d21ee6f61413(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AC57D21EE6F61413.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ac57d21ee6f61413(regime);
                    bencher.iter(|| rust_ac57d21ee6f61413(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AC57D21EE6F61413.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ac57d21ee6f61413(regime);
                    bencher.iter(|| reference_ac57d21ee6f61413(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B40AC2F85DCB22AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b40ac2f85dcb22ae(regime);
                    bencher.iter(|| native_b40ac2f85dcb22ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B40AC2F85DCB22AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b40ac2f85dcb22ae(regime);
                    bencher.iter(|| rust_b40ac2f85dcb22ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B40AC2F85DCB22AE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b40ac2f85dcb22ae(regime);
                    bencher.iter(|| reference_b40ac2f85dcb22ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9D4090AD0916B0EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9d4090ad0916b0ee(regime);
                    bencher.iter(|| native_9d4090ad0916b0ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9D4090AD0916B0EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9d4090ad0916b0ee(regime);
                    bencher.iter(|| rust_9d4090ad0916b0ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9D4090AD0916B0EE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9d4090ad0916b0ee(regime);
                    bencher.iter(|| reference_9d4090ad0916b0ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_213D6837D3893059.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_213d6837d3893059(regime);
                    bencher.iter(|| native_213d6837d3893059(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_213D6837D3893059.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_213d6837d3893059(regime);
                    bencher.iter(|| rust_213d6837d3893059(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_213D6837D3893059.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_213d6837d3893059(regime);
                    bencher.iter(|| reference_213d6837d3893059(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6702241B9501CBE4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6702241b9501cbe4(regime);
                    bencher.iter(|| native_6702241b9501cbe4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6702241B9501CBE4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6702241b9501cbe4(regime);
                    bencher.iter(|| rust_6702241b9501cbe4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6702241B9501CBE4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6702241b9501cbe4(regime);
                    bencher.iter(|| reference_6702241b9501cbe4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3AB1D7E0D63C32F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3ab1d7e0d63c32f8(regime);
                    bencher.iter(|| native_3ab1d7e0d63c32f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3AB1D7E0D63C32F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3ab1d7e0d63c32f8(regime);
                    bencher.iter(|| rust_3ab1d7e0d63c32f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3AB1D7E0D63C32F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3ab1d7e0d63c32f8(regime);
                    bencher.iter(|| reference_3ab1d7e0d63c32f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D6612CE04D0ED2A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d6612ce04d0ed2a1(regime);
                    bencher.iter(|| native_d6612ce04d0ed2a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D6612CE04D0ED2A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d6612ce04d0ed2a1(regime);
                    bencher.iter(|| rust_d6612ce04d0ed2a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D6612CE04D0ED2A1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d6612ce04d0ed2a1(regime);
                    bencher.iter(|| reference_d6612ce04d0ed2a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7FD8F33FF4B9252D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7fd8f33ff4b9252d(regime);
                    bencher.iter(|| native_7fd8f33ff4b9252d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7FD8F33FF4B9252D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7fd8f33ff4b9252d(regime);
                    bencher.iter(|| rust_7fd8f33ff4b9252d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7FD8F33FF4B9252D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7fd8f33ff4b9252d(regime);
                    bencher.iter(|| reference_7fd8f33ff4b9252d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2A8940ABE8D9717F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2a8940abe8d9717f(regime);
                    bencher.iter(|| native_2a8940abe8d9717f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2A8940ABE8D9717F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2a8940abe8d9717f(regime);
                    bencher.iter(|| rust_2a8940abe8d9717f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2A8940ABE8D9717F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2a8940abe8d9717f(regime);
                    bencher.iter(|| reference_2a8940abe8d9717f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_347699A39BE7C808.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_347699a39be7c808(regime);
                    bencher.iter(|| native_347699a39be7c808(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_347699A39BE7C808.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_347699a39be7c808(regime);
                    bencher.iter(|| rust_347699a39be7c808(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_347699A39BE7C808.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_347699a39be7c808(regime);
                    bencher.iter(|| reference_347699a39be7c808(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E44E2E4AAD4F05DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e44e2e4aad4f05dc(regime);
                    bencher.iter(|| native_e44e2e4aad4f05dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E44E2E4AAD4F05DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e44e2e4aad4f05dc(regime);
                    bencher.iter(|| rust_e44e2e4aad4f05dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E44E2E4AAD4F05DC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e44e2e4aad4f05dc(regime);
                    bencher.iter(|| reference_e44e2e4aad4f05dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ECC0358CB51B21DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ecc0358cb51b21de(regime);
                    bencher.iter(|| native_ecc0358cb51b21de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ECC0358CB51B21DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ecc0358cb51b21de(regime);
                    bencher.iter(|| rust_ecc0358cb51b21de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ECC0358CB51B21DE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ecc0358cb51b21de(regime);
                    bencher.iter(|| reference_ecc0358cb51b21de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_524F8F281A6672BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_524f8f281a6672bb(regime);
                    bencher.iter(|| native_524f8f281a6672bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_524F8F281A6672BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_524f8f281a6672bb(regime);
                    bencher.iter(|| rust_524f8f281a6672bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_524F8F281A6672BB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_524f8f281a6672bb(regime);
                    bencher.iter(|| reference_524f8f281a6672bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C92877FFC79CF2D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c92877ffc79cf2d5(regime);
                    bencher.iter(|| native_c92877ffc79cf2d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C92877FFC79CF2D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c92877ffc79cf2d5(regime);
                    bencher.iter(|| rust_c92877ffc79cf2d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C92877FFC79CF2D5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c92877ffc79cf2d5(regime);
                    bencher.iter(|| reference_c92877ffc79cf2d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_28AF5D88B91D70DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_28af5d88b91d70df(regime);
                    bencher.iter(|| native_28af5d88b91d70df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_28AF5D88B91D70DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_28af5d88b91d70df(regime);
                    bencher.iter(|| rust_28af5d88b91d70df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_28AF5D88B91D70DF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_28af5d88b91d70df(regime);
                    bencher.iter(|| reference_28af5d88b91d70df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A2149CF9D09934E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a2149cf9d09934e4(regime);
                    bencher.iter(|| native_a2149cf9d09934e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A2149CF9D09934E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a2149cf9d09934e4(regime);
                    bencher.iter(|| rust_a2149cf9d09934e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A2149CF9D09934E4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a2149cf9d09934e4(regime);
                    bencher.iter(|| reference_a2149cf9d09934e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5FF0DA95C8DAE5FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5ff0da95c8dae5fc(regime);
                    bencher.iter(|| native_5ff0da95c8dae5fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5FF0DA95C8DAE5FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5ff0da95c8dae5fc(regime);
                    bencher.iter(|| rust_5ff0da95c8dae5fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5FF0DA95C8DAE5FC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5ff0da95c8dae5fc(regime);
                    bencher.iter(|| reference_5ff0da95c8dae5fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B0C4F8FF3ACBFE50.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b0c4f8ff3acbfe50(regime);
                    bencher.iter(|| native_b0c4f8ff3acbfe50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B0C4F8FF3ACBFE50.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b0c4f8ff3acbfe50(regime);
                    bencher.iter(|| rust_b0c4f8ff3acbfe50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B0C4F8FF3ACBFE50.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b0c4f8ff3acbfe50(regime);
                    bencher.iter(|| reference_b0c4f8ff3acbfe50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_77077A620080F814.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_77077a620080f814(regime);
                    bencher.iter(|| native_77077a620080f814(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_77077A620080F814.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_77077a620080f814(regime);
                    bencher.iter(|| rust_77077a620080f814(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_77077A620080F814.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_77077a620080f814(regime);
                    bencher.iter(|| reference_77077a620080f814(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0BC40A11652E1339.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0bc40a11652e1339(regime);
                    bencher.iter(|| native_0bc40a11652e1339(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0BC40A11652E1339.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0bc40a11652e1339(regime);
                    bencher.iter(|| rust_0bc40a11652e1339(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0BC40A11652E1339.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0bc40a11652e1339(regime);
                    bencher.iter(|| reference_0bc40a11652e1339(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D6C11268B44F396E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d6c11268b44f396e(regime);
                    bencher.iter(|| native_d6c11268b44f396e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D6C11268B44F396E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d6c11268b44f396e(regime);
                    bencher.iter(|| rust_d6c11268b44f396e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D6C11268B44F396E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d6c11268b44f396e(regime);
                    bencher.iter(|| reference_d6c11268b44f396e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B78B213802242C33.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b78b213802242c33(regime);
                    bencher.iter(|| native_b78b213802242c33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B78B213802242C33.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b78b213802242c33(regime);
                    bencher.iter(|| rust_b78b213802242c33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B78B213802242C33.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b78b213802242c33(regime);
                    bencher.iter(|| reference_b78b213802242c33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DCD6F53EFEF884FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dcd6f53efef884ff(regime);
                    bencher.iter(|| native_dcd6f53efef884ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DCD6F53EFEF884FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dcd6f53efef884ff(regime);
                    bencher.iter(|| rust_dcd6f53efef884ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DCD6F53EFEF884FF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dcd6f53efef884ff(regime);
                    bencher.iter(|| reference_dcd6f53efef884ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_083DC1A82518D950.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_083dc1a82518d950(regime);
                    bencher.iter(|| native_083dc1a82518d950(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_083DC1A82518D950.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_083dc1a82518d950(regime);
                    bencher.iter(|| rust_083dc1a82518d950(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_083DC1A82518D950.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_083dc1a82518d950(regime);
                    bencher.iter(|| reference_083dc1a82518d950(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_63946BC781C8DA45.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_63946bc781c8da45(regime);
                    bencher.iter(|| native_63946bc781c8da45(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_63946BC781C8DA45.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_63946bc781c8da45(regime);
                    bencher.iter(|| rust_63946bc781c8da45(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_63946BC781C8DA45.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_63946bc781c8da45(regime);
                    bencher.iter(|| reference_63946bc781c8da45(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_376609092AA2C718.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_376609092aa2c718(regime);
                    bencher.iter(|| native_376609092aa2c718(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_376609092AA2C718.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_376609092aa2c718(regime);
                    bencher.iter(|| rust_376609092aa2c718(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_376609092AA2C718.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_376609092aa2c718(regime);
                    bencher.iter(|| reference_376609092aa2c718(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_141C2F7CEDAF4F43.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_141c2f7cedaf4f43(regime);
                    bencher.iter(|| native_141c2f7cedaf4f43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_141C2F7CEDAF4F43.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_141c2f7cedaf4f43(regime);
                    bencher.iter(|| rust_141c2f7cedaf4f43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_141C2F7CEDAF4F43.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_141c2f7cedaf4f43(regime);
                    bencher.iter(|| reference_141c2f7cedaf4f43(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_41DD024928F69E9C , RUST_41DD024928F69E9C , REFERENCE_41DD024928F69E9C , NATIVE_78B83A580E677469 , RUST_78B83A580E677469 , REFERENCE_78B83A580E677469 , NATIVE_718C5FDB97E988B0 , RUST_718C5FDB97E988B0 , REFERENCE_718C5FDB97E988B0 , NATIVE_E4BACB2A2700F7C4 , RUST_E4BACB2A2700F7C4 , REFERENCE_E4BACB2A2700F7C4 , NATIVE_ED756DBDDC221C81 , RUST_ED756DBDDC221C81 , REFERENCE_ED756DBDDC221C81 , NATIVE_AC57D21EE6F61413 , RUST_AC57D21EE6F61413 , REFERENCE_AC57D21EE6F61413 , NATIVE_B40AC2F85DCB22AE , RUST_B40AC2F85DCB22AE , REFERENCE_B40AC2F85DCB22AE , NATIVE_9D4090AD0916B0EE , RUST_9D4090AD0916B0EE , REFERENCE_9D4090AD0916B0EE , NATIVE_213D6837D3893059 , RUST_213D6837D3893059 , REFERENCE_213D6837D3893059 , NATIVE_6702241B9501CBE4 , RUST_6702241B9501CBE4 , REFERENCE_6702241B9501CBE4 , NATIVE_3AB1D7E0D63C32F8 , RUST_3AB1D7E0D63C32F8 , REFERENCE_3AB1D7E0D63C32F8 , NATIVE_D6612CE04D0ED2A1 , RUST_D6612CE04D0ED2A1 , REFERENCE_D6612CE04D0ED2A1 , NATIVE_7FD8F33FF4B9252D , RUST_7FD8F33FF4B9252D , REFERENCE_7FD8F33FF4B9252D , NATIVE_2A8940ABE8D9717F , RUST_2A8940ABE8D9717F , REFERENCE_2A8940ABE8D9717F , NATIVE_347699A39BE7C808 , RUST_347699A39BE7C808 , REFERENCE_347699A39BE7C808 , NATIVE_E44E2E4AAD4F05DC , RUST_E44E2E4AAD4F05DC , REFERENCE_E44E2E4AAD4F05DC , NATIVE_ECC0358CB51B21DE , RUST_ECC0358CB51B21DE , REFERENCE_ECC0358CB51B21DE , NATIVE_524F8F281A6672BB , RUST_524F8F281A6672BB , REFERENCE_524F8F281A6672BB , NATIVE_C92877FFC79CF2D5 , RUST_C92877FFC79CF2D5 , REFERENCE_C92877FFC79CF2D5 , NATIVE_28AF5D88B91D70DF , RUST_28AF5D88B91D70DF , REFERENCE_28AF5D88B91D70DF , NATIVE_A2149CF9D09934E4 , RUST_A2149CF9D09934E4 , REFERENCE_A2149CF9D09934E4 , NATIVE_5FF0DA95C8DAE5FC , RUST_5FF0DA95C8DAE5FC , REFERENCE_5FF0DA95C8DAE5FC , NATIVE_B0C4F8FF3ACBFE50 , RUST_B0C4F8FF3ACBFE50 , REFERENCE_B0C4F8FF3ACBFE50 , NATIVE_77077A620080F814 , RUST_77077A620080F814 , REFERENCE_77077A620080F814 , NATIVE_0BC40A11652E1339 , RUST_0BC40A11652E1339 , REFERENCE_0BC40A11652E1339 , NATIVE_D6C11268B44F396E , RUST_D6C11268B44F396E , REFERENCE_D6C11268B44F396E , NATIVE_B78B213802242C33 , RUST_B78B213802242C33 , REFERENCE_B78B213802242C33 , NATIVE_DCD6F53EFEF884FF , RUST_DCD6F53EFEF884FF , REFERENCE_DCD6F53EFEF884FF , NATIVE_083DC1A82518D950 , RUST_083DC1A82518D950 , REFERENCE_083DC1A82518D950 , NATIVE_63946BC781C8DA45 , RUST_63946BC781C8DA45 , REFERENCE_63946BC781C8DA45 , NATIVE_376609092AA2C718 , RUST_376609092AA2C718 , REFERENCE_376609092AA2C718 , NATIVE_141C2F7CEDAF4F43 , RUST_141C2F7CEDAF4F43 , REFERENCE_141C2F7CEDAF4F43] , } , } ,);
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
