//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_alternation_ascii_anchored_000";
regexity::regex!(
    Native0,
    "(writes in|writes:|wrote:|says:|said:|^In article|^Quoted from|^\\||^>)",
    dialect = Python
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(writes in|writes:|wrote:|says:|said:|^In article|^Quoted from|^\\||^>)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(^|[_.])id(\\.|$)", dialect = Python);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(^|[_.])id(\\.|$)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(detail|internal)s?$", dialect = Python);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(detail|internal)s?$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(\\r\\n|\\r|\\n)\\z", dialect = Python);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(\\r\\n|\\r|\\n)\\z", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^(bc1[a-zA-Z0-9]{6,87}|[13][a-km-zA-HJ-NP-Z0-9]{25,34})$",
    dialect = Python
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^(bc1[a-zA-Z0-9]{6,87}|[13][a-km-zA-HJ-NP-Z0-9]{25,34})$",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^([A-Z0-9]|[A-Z0-9][A-Z0-9._-]*[A-Z0-9])$",
    dialect = Python
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^([A-Z0-9]|[A-Z0-9][A-Z0-9._-]*[A-Z0-9])$",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^(__Z|_+swift)", dialect = Python);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^(__Z|_+swift)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^(>>>|\\.\\.\\.)( |$)", dialect = Python);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^(>>>|\\.\\.\\.)( |$)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^(intercept-|analyze-|)c(c|\\+\\+)$",
    dialect = Python
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^(intercept-|analyze-|)c(c|\\+\\+)$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^(http|https|file):", dialect = Python);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^(http|https|file):", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^(http|https|file)://", dialect = Python);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^(http|https|file)://", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^[a-z0-9][a-z0-9-]*[a-z0-9]$|^[a-z0-9]$",
    dialect = Python
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^[a-z0-9][a-z0-9-]*[a-z0-9]$|^[a-z0-9]$",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^[A-Za-z0-9_][A-Za-z0-9_.-]*[A-Za-z0-9_]$|^[A-Za-z0-9_]$",
    dialect = Python
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^[A-Za-z0-9_][A-Za-z0-9_.-]*[A-Za-z0-9_]$|^[A-Za-z0-9_]$",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^[A-Za-z0-9_.-]+\\.(json|mrs)$", dialect = Python);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^[A-Za-z0-9_.-]+\\.(json|mrs)$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^(www\\.)?(youtube\\.com|youtu\\.be)$",
    dialect = Python
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^(www\\.)?(youtube\\.com|youtu\\.be)$",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "^(head\\.)?(reassemble_blocks|convs|fusion_blocks|conv_depth)\\.",
    dialect = Python
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "^(head\\.)?(reassemble_blocks|convs|fusion_blocks|conv_depth)\\.",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^(www\\.)?vk\\.(com|ru)$", dialect = Python);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^(www\\.)?vk\\.(com|ru)$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^(www\\.|m\\.|web\\.)?ok\\.ru$", dialect = Python);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^(www\\.|m\\.|web\\.)?ok\\.ru$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^[-]{0,2}pass[-]?(word|wd)?", dialect = Python);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^[-]{0,2}pass[-]?(word|wd)?", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^>>>( |$)", dialect = Python);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^>>>( |$)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^llvm-g(cc|\\+\\+)$", dialect = Python);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^llvm-g(cc|\\+\\+)$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^:(attr|func|meth):", dialect = Python);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^:(attr|func|meth):", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^agent-avatars/[0-9a-f]{32}\\.(png|jpg|webp)$",
    dialect = Python
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^agent-avatars/[0-9a-f]{32}\\.(png|jpg|webp)$",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^(http:)|^(https:)", dialect = Python);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^(http:)|^(https:)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^(?:[a-zA-Z][a-zA-Z0-9+-]*:|/)", dialect = Python);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^(?:[a-zA-Z][a-zA-Z0-9+-]*:|/)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^~?/[A-Za-z0-9._/-]*$|^~$", dialect = Python);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^~?/[A-Za-z0-9._/-]*$|^~$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^[,&^\\|\\*/\\+-]|^is |^not |^in |^and |^or ",
    dialect = Python
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^[,&^\\|\\*/\\+-]|^is |^not |^in |^and |^or ",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^(?:0|[1-9][0-9]*)$", dialect = Python);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^(?:0|[1-9][0-9]*)$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^(?:_sa_|__)", dialect = Python);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^(?:_sa_|__)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^(?:DEFERRED|IMMEDIATE)$", dialect = Python);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^(?:DEFERRED|IMMEDIATE)$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "^(?:claude|gpt)-[a-z0-9][a-z0-9.-]*$",
    dialect = Python
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "^(?:claude|gpt)-[a-z0-9][a-z0-9.-]*$",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "^(?:DPI-1010|DPI-1080|DPY-1001|DPY-4011)",
    dialect = Python
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "^(?:DPI-1010|DPI-1080|DPY-1001|DPY-4011)",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 3245usize,
        id: "52896cf3f8dabecc",
        pattern: "(writes in|writes:|wrote:|says:|said:|^In article|^Quoted from|^\\||^>)",
        engine: "Python re",
        url: "https://github.com/scikit-learn/scikit-learn/blob/a456b324bc68cf86ef4394f36debe83d829fb124/sklearn/datasets/_twenty_newsgroups.py#L117",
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
        index: 2954usize,
        id: "8df141d77675a1c1",
        pattern: "(^|[_.])id(\\.|$)",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/YoutubeDL.py#L1391",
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
        index: 15065usize,
        id: "85ddc1582d1ec5e4",
        pattern: "(detail|internal)s?$",
        engine: "Python re",
        url: "https://github.com/mongodb/mongo/blob/a892cf58cad90c63811cb92f4f4133f5a20aa6b9/modules_poc/mod_scanner.py#L233",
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
        index: 2821usize,
        id: "48c6c12112dbde98",
        pattern: "(\\r\\n|\\r|\\n)\\z",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/email/feedparser.py#L33",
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
        index: 15516usize,
        id: "5e158f2ab7e79b52",
        pattern: "^(bc1[a-zA-Z0-9]{6,87}|[13][a-km-zA-HJ-NP-Z0-9]{25,34})$",
        engine: "Python re",
        url: "https://github.com/mihsan02/prima-ojk/blob/8a1e7ee7e85c4fc137036b265822b002e34f135a/prima-backend/app.py#L277",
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
        index: 9702usize,
        id: "5ef77c91cacb10b6",
        pattern: "^([A-Z0-9]|[A-Z0-9][A-Z0-9._-]*[A-Z0-9])$",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_internal/metadata/base.py#L619",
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
        index: 15427usize,
        id: "11a8a4a3b3cec167",
        pattern: "^(__Z|_+swift)",
        engine: "Python re",
        url: "https://github.com/JWIMaster/Swift-5.10.1-for-iOS-6/blob/1f2dccbc1251c6e4d65c054d77b99666a5194de7/utils/cmpcodesize/cmpcodesize/compare.py#L19",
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
        index: 8990usize,
        id: "2c4dab70791b297d",
        pattern: "^(>>>|\\.\\.\\.)( |$)",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/core/inputtransformer2.py#L193",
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
        index: 15112usize,
        id: "8459a90651f58ac7",
        pattern: "^(intercept-|analyze-|)c(c|\\+\\+)$",
        engine: "Python re",
        url: "https://github.com/Kaz205/clang-releases/blob/521d7a79531a35ffe01b2118051ad976c7b1e2f5/lib/libscanbuild/compilation.py#L52",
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
        index: 10192usize,
        id: "52d6b3f3b6d61dff",
        pattern: "^(http|https|file):",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_internal/req/req_file.py#L40",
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
        index: 10193usize,
        id: "b72c29d4605a196d",
        pattern: "^(http|https|file)://",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_internal/utils/pylock.py#L132",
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
        index: 15332usize,
        id: "742f763d4d0448d8",
        pattern: "^[a-z0-9][a-z0-9-]*[a-z0-9]$|^[a-z0-9]$",
        engine: "Python re",
        url: "https://github.com/Agenticstiger/forge-cli/blob/21af04556ad9a06dae2f7d44f92b7e90edc83929/fluid_build/cli/import_workflow/dbt.py#L1603",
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
        index: 15327usize,
        id: "f8215381033a0bb4",
        pattern: "^[A-Za-z0-9_][A-Za-z0-9_.-]*[A-Za-z0-9_]$|^[A-Za-z0-9_]$",
        engine: "Python re",
        url: "https://github.com/Agenticstiger/forge-cli/blob/21af04556ad9a06dae2f7d44f92b7e90edc83929/fluid_build/cli/import_workflow/dbt.py#L67",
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
        index: 15443usize,
        id: "8fc1bfaec3c41c6d",
        pattern: "^[A-Za-z0-9_.-]+\\.(json|mrs)$",
        engine: "Python re",
        url: "https://github.com/misaka-cpu/privdns-gateway/blob/65c399a13fd653758dac18240a40e8cd3a11a679/deploy/bot/cfgrestore.py#L66",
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
        index: 15307usize,
        id: "e9bc3a0cd91d936a",
        pattern: "^(www\\.)?(youtube\\.com|youtu\\.be)$",
        engine: "Python re",
        url: "https://github.com/falexsun/PRIZMA/blob/dbf693cbc51b5c911dc83865589967ba2a558a8f/backend/app/services/url_normalize.py#L16",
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
        index: 10155usize,
        id: "abb874c1fa4672c2",
        pattern: "^(head\\.)?(reassemble_blocks|convs|fusion_blocks|conv_depth)\\.",
        engine: "Python regex",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/models/chmv2/convert_chmv2_to_hf.py#L164",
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
        index: 15303usize,
        id: "4af373578e8816e0",
        pattern: "^(www\\.)?vk\\.(com|ru)$",
        engine: "Python re",
        url: "https://github.com/falexsun/PRIZMA/blob/dbf693cbc51b5c911dc83865589967ba2a558a8f/backend/app/services/url_normalize.py#L12",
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
        index: 15315usize,
        id: "9ad303817dc1ff64",
        pattern: "^(www\\.|m\\.|web\\.)?ok\\.ru$",
        engine: "Python re",
        url: "https://github.com/falexsun/PRIZMA/blob/dbf693cbc51b5c911dc83865589967ba2a558a8f/backend/app/services/url_normalize.py#L27",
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
        index: 11002usize,
        id: "8ed068888e4895ee",
        pattern: "^[-]{0,2}pass[-]?(word|wd)?",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/basic.py#L193",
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
        index: 10619usize,
        id: "1d72d7657984790c",
        pattern: "^>>>( |$)",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/core/inputtransformer2.py#L194",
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
        index: 15115usize,
        id: "d350d9e2acbbcddb",
        pattern: "^llvm-g(cc|\\+\\+)$",
        engine: "Python re",
        url: "https://github.com/Kaz205/clang-releases/blob/521d7a79531a35ffe01b2118051ad976c7b1e2f5/lib/libscanbuild/compilation.py#L55",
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
        index: 10533usize,
        id: "68e423e93e13fca3",
        pattern: "^:(attr|func|meth):",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/util/deprecations.py#L164",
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
        index: 15418usize,
        id: "507975d85b1bfdd8",
        pattern: "^agent-avatars/[0-9a-f]{32}\\.(png|jpg|webp)$",
        engine: "Python re",
        url: "https://github.com/Clawdi-AI/clawdi/blob/6d03d2f5dc07d084e93e31191b548d83ecc5b90c/backend/app/routes/sessions.py#L156",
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
        index: 10158usize,
        id: "1bdb60ff372e6560",
        pattern: "^(http:)|^(https:)",
        engine: "Python re",
        url: "https://github.com/explosion/spaCy/blob/26b4d1dc04a812f426e4bef3e8a1b6f159d6f048/.github/validate_universe_json.py#L13",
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
        index: 15042usize,
        id: "ca18c81b7e60270e",
        pattern: "^(?:[a-zA-Z][a-zA-Z0-9+-]*:|/)",
        engine: "Python re",
        url: "https://github.com/ndg63276/alexa-sky-hd/blob/cc657a9199ea2191d6ec320a36798f556eae2306/urllib3/util/url.py#L18",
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
        index: 15094usize,
        id: "a08ded04f8423222",
        pattern: "^~?/[A-Za-z0-9._/-]*$|^~$",
        engine: "Python re",
        url: "https://github.com/CedricRiedel/Odysseus1/blob/051751adcda2f5177e11ba18b32965f67933c712/routes/cookbook_helpers.py#L33",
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
        index: 10982usize,
        id: "a49582e13bd73e7a",
        pattern: "^[,&^\\|\\*/\\+-]|^is |^not |^in |^and |^or ",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/core/prefilter.py#L50",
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
        index: 9066usize,
        id: "9b2cfc29751da168",
        pattern: "^(?:0|[1-9][0-9]*)$",
        engine: "Python re",
        url: "https://github.com/mitmproxy/mitmproxy/blob/2ac5b089d953585c66026a53f678270e094e48e5/mitmproxy/net/http/validate.py#L16",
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
        index: 9234usize,
        id: "fcf61dcd4f0aae71",
        pattern: "^(?:_sa_|__)",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/orm/decl_base.py#L473",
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
        index: 9096usize,
        id: "e9689c011753c6ed",
        pattern: "^(?:DEFERRED|IMMEDIATE)$",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/sql/compiler.py#L265",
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
        index: 15487usize,
        id: "0ce912cd70f8417e",
        pattern: "^(?:claude|gpt)-[a-z0-9][a-z0-9.-]*$",
        engine: "Python re",
        url: "https://github.com/McClain-Thiel/OmniSci/blob/922625532f94df5ec745affe5f52a751e296a2e2/omnigent/model_override.py#L163",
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
        index: 9098usize,
        id: "0e428cb49ebef422",
        pattern: "^(?:DPI-1010|DPI-1080|DPY-1001|DPY-4011)",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/dialects/oracle/cx_oracle.py#L1665",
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
    fn setup_native_52896cf3f8dabecc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_52896CF3F8DABECC,
        GROUP_NAME,
        "count_python_writes_in_writes_wrote_52896cf3f8dabecc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_52896cf3f8dabecc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_52896cf3f8dabecc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_52896cf3f8dabecc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_52896cf3f8dabecc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_52896cf3f8dabecc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_52896cf3f8dabecc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_52896cf3f8dabecc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_52896cf3f8dabecc)]
    #[bench::space_run(args = (8usize), setup = setup_native_52896cf3f8dabecc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_52896cf3f8dabecc)]
    #[bench::alternating(args = (10usize), setup = setup_native_52896cf3f8dabecc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_52896cf3f8dabecc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_52896cf3f8dabecc)]
    fn native_52896cf3f8dabecc(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_52896cf3f8dabecc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_52896cf3f8dabecc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_52896CF3F8DABECC,
        GROUP_NAME,
        "count_rust_writes_in_writes_wrote_52896cf3f8dabecc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_52896cf3f8dabecc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_52896cf3f8dabecc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_52896cf3f8dabecc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_52896cf3f8dabecc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_52896cf3f8dabecc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_52896cf3f8dabecc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_52896cf3f8dabecc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_52896cf3f8dabecc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_52896cf3f8dabecc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_52896cf3f8dabecc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_52896cf3f8dabecc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_52896cf3f8dabecc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_52896cf3f8dabecc)]
    fn rust_52896cf3f8dabecc(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_52896cf3f8dabecc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_52896cf3f8dabecc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_52896CF3F8DABECC,
        GROUP_NAME,
        "count_rust_writes_in_writes_wrote_52896cf3f8dabecc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_52896cf3f8dabecc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_52896cf3f8dabecc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_52896cf3f8dabecc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_52896cf3f8dabecc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_52896cf3f8dabecc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_52896cf3f8dabecc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_52896cf3f8dabecc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_52896cf3f8dabecc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_52896cf3f8dabecc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_52896cf3f8dabecc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_52896cf3f8dabecc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_52896cf3f8dabecc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_52896cf3f8dabecc)]
    fn reference_52896cf3f8dabecc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_52896cf3f8dabecc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8df141d77675a1c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8DF141D77675A1C1,
        GROUP_NAME,
        "count_python_id_8df141d77675a1c1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8df141d77675a1c1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8df141d77675a1c1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8df141d77675a1c1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8df141d77675a1c1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8df141d77675a1c1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8df141d77675a1c1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8df141d77675a1c1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8df141d77675a1c1)]
    #[bench::space_run(args = (8usize), setup = setup_native_8df141d77675a1c1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8df141d77675a1c1)]
    #[bench::alternating(args = (10usize), setup = setup_native_8df141d77675a1c1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8df141d77675a1c1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8df141d77675a1c1)]
    fn native_8df141d77675a1c1(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8df141d77675a1c1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8df141d77675a1c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8DF141D77675A1C1, GROUP_NAME, "count_rust_id_8df141d77675a1c1")]
    #[bench::empty(args = (0usize), setup = setup_rust_8df141d77675a1c1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8df141d77675a1c1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8df141d77675a1c1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8df141d77675a1c1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8df141d77675a1c1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8df141d77675a1c1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8df141d77675a1c1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8df141d77675a1c1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8df141d77675a1c1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8df141d77675a1c1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8df141d77675a1c1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8df141d77675a1c1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8df141d77675a1c1)]
    fn rust_8df141d77675a1c1(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8df141d77675a1c1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8df141d77675a1c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8DF141D77675A1C1,
        GROUP_NAME,
        "count_rust_id_8df141d77675a1c1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8df141d77675a1c1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8df141d77675a1c1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8df141d77675a1c1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8df141d77675a1c1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8df141d77675a1c1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8df141d77675a1c1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8df141d77675a1c1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8df141d77675a1c1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8df141d77675a1c1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8df141d77675a1c1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8df141d77675a1c1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8df141d77675a1c1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8df141d77675a1c1)]
    fn reference_8df141d77675a1c1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8df141d77675a1c1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_85ddc1582d1ec5e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_85DDC1582D1EC5E4,
        GROUP_NAME,
        "count_python_detail_internal_s_85ddc1582d1ec5e4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_85ddc1582d1ec5e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_85ddc1582d1ec5e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_85ddc1582d1ec5e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_85ddc1582d1ec5e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_85ddc1582d1ec5e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_85ddc1582d1ec5e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_85ddc1582d1ec5e4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_85ddc1582d1ec5e4)]
    #[bench::space_run(args = (8usize), setup = setup_native_85ddc1582d1ec5e4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_85ddc1582d1ec5e4)]
    #[bench::alternating(args = (10usize), setup = setup_native_85ddc1582d1ec5e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_85ddc1582d1ec5e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_85ddc1582d1ec5e4)]
    fn native_85ddc1582d1ec5e4(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_85ddc1582d1ec5e4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_85ddc1582d1ec5e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_85DDC1582D1EC5E4,
        GROUP_NAME,
        "count_rust_detail_internal_s_85ddc1582d1ec5e4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_85ddc1582d1ec5e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_85ddc1582d1ec5e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_85ddc1582d1ec5e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_85ddc1582d1ec5e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_85ddc1582d1ec5e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_85ddc1582d1ec5e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_85ddc1582d1ec5e4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_85ddc1582d1ec5e4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_85ddc1582d1ec5e4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_85ddc1582d1ec5e4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_85ddc1582d1ec5e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_85ddc1582d1ec5e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_85ddc1582d1ec5e4)]
    fn rust_85ddc1582d1ec5e4(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_85ddc1582d1ec5e4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_85ddc1582d1ec5e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_85DDC1582D1EC5E4,
        GROUP_NAME,
        "count_rust_detail_internal_s_85ddc1582d1ec5e4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_85ddc1582d1ec5e4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_85ddc1582d1ec5e4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_85ddc1582d1ec5e4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_85ddc1582d1ec5e4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_85ddc1582d1ec5e4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_85ddc1582d1ec5e4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_85ddc1582d1ec5e4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_85ddc1582d1ec5e4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_85ddc1582d1ec5e4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_85ddc1582d1ec5e4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_85ddc1582d1ec5e4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_85ddc1582d1ec5e4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_85ddc1582d1ec5e4)]
    fn reference_85ddc1582d1ec5e4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_85ddc1582d1ec5e4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_48c6c12112dbde98(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_48C6C12112DBDE98,
        GROUP_NAME,
        "count_python_r_n_r_n_48c6c12112dbde98"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_48c6c12112dbde98)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_48c6c12112dbde98)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_48c6c12112dbde98)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_48c6c12112dbde98)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_48c6c12112dbde98)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_48c6c12112dbde98)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_48c6c12112dbde98)]
    #[bench::zero_run(args = (7usize), setup = setup_native_48c6c12112dbde98)]
    #[bench::space_run(args = (8usize), setup = setup_native_48c6c12112dbde98)]
    #[bench::newline_run(args = (9usize), setup = setup_native_48c6c12112dbde98)]
    #[bench::alternating(args = (10usize), setup = setup_native_48c6c12112dbde98)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_48c6c12112dbde98)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_48c6c12112dbde98)]
    fn native_48c6c12112dbde98(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_48c6c12112dbde98"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_48c6c12112dbde98(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_48C6C12112DBDE98,
        GROUP_NAME,
        "count_rust_r_n_r_n_48c6c12112dbde98"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_48c6c12112dbde98)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_48c6c12112dbde98)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_48c6c12112dbde98)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_48c6c12112dbde98)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_48c6c12112dbde98)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_48c6c12112dbde98)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_48c6c12112dbde98)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_48c6c12112dbde98)]
    #[bench::space_run(args = (8usize), setup = setup_rust_48c6c12112dbde98)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_48c6c12112dbde98)]
    #[bench::alternating(args = (10usize), setup = setup_rust_48c6c12112dbde98)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_48c6c12112dbde98)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_48c6c12112dbde98)]
    fn rust_48c6c12112dbde98(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_48c6c12112dbde98"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_48c6c12112dbde98(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_48C6C12112DBDE98,
        GROUP_NAME,
        "count_rust_r_n_r_n_48c6c12112dbde98"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_48c6c12112dbde98)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_48c6c12112dbde98)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_48c6c12112dbde98)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_48c6c12112dbde98)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_48c6c12112dbde98)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_48c6c12112dbde98)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_48c6c12112dbde98)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_48c6c12112dbde98)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_48c6c12112dbde98)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_48c6c12112dbde98)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_48c6c12112dbde98)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_48c6c12112dbde98)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_48c6c12112dbde98)]
    fn reference_48c6c12112dbde98(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_48c6c12112dbde98"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5e158f2ab7e79b52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5E158F2AB7E79B52,
        GROUP_NAME,
        "count_python_bc1_a_za_z0_5e158f2ab7e79b52"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5e158f2ab7e79b52)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5e158f2ab7e79b52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5e158f2ab7e79b52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5e158f2ab7e79b52)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5e158f2ab7e79b52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5e158f2ab7e79b52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5e158f2ab7e79b52)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5e158f2ab7e79b52)]
    #[bench::space_run(args = (8usize), setup = setup_native_5e158f2ab7e79b52)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5e158f2ab7e79b52)]
    #[bench::alternating(args = (10usize), setup = setup_native_5e158f2ab7e79b52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5e158f2ab7e79b52)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5e158f2ab7e79b52)]
    fn native_5e158f2ab7e79b52(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5e158f2ab7e79b52"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5e158f2ab7e79b52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5E158F2AB7E79B52,
        GROUP_NAME,
        "count_rust_bc1_a_za_z0_5e158f2ab7e79b52"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5e158f2ab7e79b52)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5e158f2ab7e79b52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5e158f2ab7e79b52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5e158f2ab7e79b52)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5e158f2ab7e79b52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5e158f2ab7e79b52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5e158f2ab7e79b52)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5e158f2ab7e79b52)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5e158f2ab7e79b52)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5e158f2ab7e79b52)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5e158f2ab7e79b52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5e158f2ab7e79b52)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5e158f2ab7e79b52)]
    fn rust_5e158f2ab7e79b52(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5e158f2ab7e79b52"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5e158f2ab7e79b52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5E158F2AB7E79B52,
        GROUP_NAME,
        "count_rust_bc1_a_za_z0_5e158f2ab7e79b52"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5e158f2ab7e79b52)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5e158f2ab7e79b52)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5e158f2ab7e79b52)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5e158f2ab7e79b52)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5e158f2ab7e79b52)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5e158f2ab7e79b52)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5e158f2ab7e79b52)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5e158f2ab7e79b52)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5e158f2ab7e79b52)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5e158f2ab7e79b52)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5e158f2ab7e79b52)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5e158f2ab7e79b52)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5e158f2ab7e79b52)]
    fn reference_5e158f2ab7e79b52(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5e158f2ab7e79b52"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5ef77c91cacb10b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5EF77C91CACB10B6,
        GROUP_NAME,
        "count_python_a_z0_9_a_5ef77c91cacb10b6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5ef77c91cacb10b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5ef77c91cacb10b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5ef77c91cacb10b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5ef77c91cacb10b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5ef77c91cacb10b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5ef77c91cacb10b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5ef77c91cacb10b6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5ef77c91cacb10b6)]
    #[bench::space_run(args = (8usize), setup = setup_native_5ef77c91cacb10b6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5ef77c91cacb10b6)]
    #[bench::alternating(args = (10usize), setup = setup_native_5ef77c91cacb10b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5ef77c91cacb10b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5ef77c91cacb10b6)]
    fn native_5ef77c91cacb10b6(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5ef77c91cacb10b6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5ef77c91cacb10b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5EF77C91CACB10B6,
        GROUP_NAME,
        "count_rust_a_z0_9_a_5ef77c91cacb10b6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5ef77c91cacb10b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5ef77c91cacb10b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5ef77c91cacb10b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5ef77c91cacb10b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5ef77c91cacb10b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5ef77c91cacb10b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5ef77c91cacb10b6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5ef77c91cacb10b6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5ef77c91cacb10b6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5ef77c91cacb10b6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5ef77c91cacb10b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5ef77c91cacb10b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5ef77c91cacb10b6)]
    fn rust_5ef77c91cacb10b6(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5ef77c91cacb10b6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5ef77c91cacb10b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5EF77C91CACB10B6,
        GROUP_NAME,
        "count_rust_a_z0_9_a_5ef77c91cacb10b6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5ef77c91cacb10b6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5ef77c91cacb10b6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5ef77c91cacb10b6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5ef77c91cacb10b6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5ef77c91cacb10b6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5ef77c91cacb10b6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5ef77c91cacb10b6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5ef77c91cacb10b6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5ef77c91cacb10b6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5ef77c91cacb10b6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5ef77c91cacb10b6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5ef77c91cacb10b6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5ef77c91cacb10b6)]
    fn reference_5ef77c91cacb10b6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5ef77c91cacb10b6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_11a8a4a3b3cec167(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_11A8A4A3B3CEC167,
        GROUP_NAME,
        "count_python_z_swift_11a8a4a3b3cec167"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_11a8a4a3b3cec167)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_11a8a4a3b3cec167)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_11a8a4a3b3cec167)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_11a8a4a3b3cec167)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_11a8a4a3b3cec167)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_11a8a4a3b3cec167)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_11a8a4a3b3cec167)]
    #[bench::zero_run(args = (7usize), setup = setup_native_11a8a4a3b3cec167)]
    #[bench::space_run(args = (8usize), setup = setup_native_11a8a4a3b3cec167)]
    #[bench::newline_run(args = (9usize), setup = setup_native_11a8a4a3b3cec167)]
    #[bench::alternating(args = (10usize), setup = setup_native_11a8a4a3b3cec167)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_11a8a4a3b3cec167)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_11a8a4a3b3cec167)]
    fn native_11a8a4a3b3cec167(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_11a8a4a3b3cec167"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_11a8a4a3b3cec167(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_11A8A4A3B3CEC167,
        GROUP_NAME,
        "count_rust_z_swift_11a8a4a3b3cec167"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_11a8a4a3b3cec167)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_11a8a4a3b3cec167)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_11a8a4a3b3cec167)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_11a8a4a3b3cec167)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_11a8a4a3b3cec167)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_11a8a4a3b3cec167)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_11a8a4a3b3cec167)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_11a8a4a3b3cec167)]
    #[bench::space_run(args = (8usize), setup = setup_rust_11a8a4a3b3cec167)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_11a8a4a3b3cec167)]
    #[bench::alternating(args = (10usize), setup = setup_rust_11a8a4a3b3cec167)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_11a8a4a3b3cec167)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_11a8a4a3b3cec167)]
    fn rust_11a8a4a3b3cec167(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_11a8a4a3b3cec167"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_11a8a4a3b3cec167(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_11A8A4A3B3CEC167,
        GROUP_NAME,
        "count_rust_z_swift_11a8a4a3b3cec167"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_11a8a4a3b3cec167)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_11a8a4a3b3cec167)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_11a8a4a3b3cec167)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_11a8a4a3b3cec167)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_11a8a4a3b3cec167)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_11a8a4a3b3cec167)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_11a8a4a3b3cec167)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_11a8a4a3b3cec167)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_11a8a4a3b3cec167)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_11a8a4a3b3cec167)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_11a8a4a3b3cec167)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_11a8a4a3b3cec167)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_11a8a4a3b3cec167)]
    fn reference_11a8a4a3b3cec167(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_11a8a4a3b3cec167"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2c4dab70791b297d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2C4DAB70791B297D,
        GROUP_NAME,
        "count_python_pattern_2c4dab70791b297d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2c4dab70791b297d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2c4dab70791b297d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2c4dab70791b297d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2c4dab70791b297d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2c4dab70791b297d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2c4dab70791b297d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2c4dab70791b297d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2c4dab70791b297d)]
    #[bench::space_run(args = (8usize), setup = setup_native_2c4dab70791b297d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2c4dab70791b297d)]
    #[bench::alternating(args = (10usize), setup = setup_native_2c4dab70791b297d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2c4dab70791b297d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2c4dab70791b297d)]
    fn native_2c4dab70791b297d(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2c4dab70791b297d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2c4dab70791b297d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2C4DAB70791B297D,
        GROUP_NAME,
        "count_rust_pattern_2c4dab70791b297d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2c4dab70791b297d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2c4dab70791b297d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2c4dab70791b297d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2c4dab70791b297d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2c4dab70791b297d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2c4dab70791b297d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2c4dab70791b297d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2c4dab70791b297d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2c4dab70791b297d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2c4dab70791b297d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2c4dab70791b297d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2c4dab70791b297d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2c4dab70791b297d)]
    fn rust_2c4dab70791b297d(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2c4dab70791b297d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2c4dab70791b297d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2C4DAB70791B297D,
        GROUP_NAME,
        "count_rust_pattern_2c4dab70791b297d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2c4dab70791b297d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2c4dab70791b297d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2c4dab70791b297d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2c4dab70791b297d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2c4dab70791b297d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2c4dab70791b297d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2c4dab70791b297d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2c4dab70791b297d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2c4dab70791b297d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2c4dab70791b297d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2c4dab70791b297d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2c4dab70791b297d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2c4dab70791b297d)]
    fn reference_2c4dab70791b297d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2c4dab70791b297d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8459a90651f58ac7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8459A90651F58AC7,
        GROUP_NAME,
        "count_python_intercept_analyze_c_c_8459a90651f58ac7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8459a90651f58ac7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8459a90651f58ac7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8459a90651f58ac7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8459a90651f58ac7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8459a90651f58ac7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8459a90651f58ac7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8459a90651f58ac7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8459a90651f58ac7)]
    #[bench::space_run(args = (8usize), setup = setup_native_8459a90651f58ac7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8459a90651f58ac7)]
    #[bench::alternating(args = (10usize), setup = setup_native_8459a90651f58ac7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8459a90651f58ac7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8459a90651f58ac7)]
    fn native_8459a90651f58ac7(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8459a90651f58ac7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8459a90651f58ac7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8459A90651F58AC7,
        GROUP_NAME,
        "count_rust_intercept_analyze_c_c_8459a90651f58ac7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8459a90651f58ac7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8459a90651f58ac7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8459a90651f58ac7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8459a90651f58ac7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8459a90651f58ac7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8459a90651f58ac7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8459a90651f58ac7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8459a90651f58ac7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8459a90651f58ac7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8459a90651f58ac7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8459a90651f58ac7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8459a90651f58ac7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8459a90651f58ac7)]
    fn rust_8459a90651f58ac7(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8459a90651f58ac7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8459a90651f58ac7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8459A90651F58AC7,
        GROUP_NAME,
        "count_rust_intercept_analyze_c_c_8459a90651f58ac7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8459a90651f58ac7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8459a90651f58ac7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8459a90651f58ac7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8459a90651f58ac7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8459a90651f58ac7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8459a90651f58ac7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8459a90651f58ac7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8459a90651f58ac7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8459a90651f58ac7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8459a90651f58ac7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8459a90651f58ac7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8459a90651f58ac7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8459a90651f58ac7)]
    fn reference_8459a90651f58ac7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8459a90651f58ac7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_52d6b3f3b6d61dff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_52D6B3F3B6D61DFF,
        GROUP_NAME,
        "count_python_http_https_file_52d6b3f3b6d61dff"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_52d6b3f3b6d61dff)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_52d6b3f3b6d61dff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_52d6b3f3b6d61dff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_52d6b3f3b6d61dff)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_52d6b3f3b6d61dff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_52d6b3f3b6d61dff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_52d6b3f3b6d61dff)]
    #[bench::zero_run(args = (7usize), setup = setup_native_52d6b3f3b6d61dff)]
    #[bench::space_run(args = (8usize), setup = setup_native_52d6b3f3b6d61dff)]
    #[bench::newline_run(args = (9usize), setup = setup_native_52d6b3f3b6d61dff)]
    #[bench::alternating(args = (10usize), setup = setup_native_52d6b3f3b6d61dff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_52d6b3f3b6d61dff)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_52d6b3f3b6d61dff)]
    fn native_52d6b3f3b6d61dff(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_52d6b3f3b6d61dff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_52d6b3f3b6d61dff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_52D6B3F3B6D61DFF,
        GROUP_NAME,
        "count_rust_http_https_file_52d6b3f3b6d61dff"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_52d6b3f3b6d61dff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_52d6b3f3b6d61dff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_52d6b3f3b6d61dff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_52d6b3f3b6d61dff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_52d6b3f3b6d61dff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_52d6b3f3b6d61dff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_52d6b3f3b6d61dff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_52d6b3f3b6d61dff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_52d6b3f3b6d61dff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_52d6b3f3b6d61dff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_52d6b3f3b6d61dff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_52d6b3f3b6d61dff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_52d6b3f3b6d61dff)]
    fn rust_52d6b3f3b6d61dff(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_52d6b3f3b6d61dff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_52d6b3f3b6d61dff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_52D6B3F3B6D61DFF,
        GROUP_NAME,
        "count_rust_http_https_file_52d6b3f3b6d61dff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_52d6b3f3b6d61dff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_52d6b3f3b6d61dff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_52d6b3f3b6d61dff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_52d6b3f3b6d61dff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_52d6b3f3b6d61dff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_52d6b3f3b6d61dff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_52d6b3f3b6d61dff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_52d6b3f3b6d61dff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_52d6b3f3b6d61dff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_52d6b3f3b6d61dff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_52d6b3f3b6d61dff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_52d6b3f3b6d61dff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_52d6b3f3b6d61dff)]
    fn reference_52d6b3f3b6d61dff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_52d6b3f3b6d61dff"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b72c29d4605a196d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B72C29D4605A196D,
        GROUP_NAME,
        "count_python_http_https_file_b72c29d4605a196d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b72c29d4605a196d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b72c29d4605a196d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b72c29d4605a196d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b72c29d4605a196d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b72c29d4605a196d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b72c29d4605a196d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b72c29d4605a196d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b72c29d4605a196d)]
    #[bench::space_run(args = (8usize), setup = setup_native_b72c29d4605a196d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b72c29d4605a196d)]
    #[bench::alternating(args = (10usize), setup = setup_native_b72c29d4605a196d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b72c29d4605a196d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b72c29d4605a196d)]
    fn native_b72c29d4605a196d(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b72c29d4605a196d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b72c29d4605a196d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B72C29D4605A196D,
        GROUP_NAME,
        "count_rust_http_https_file_b72c29d4605a196d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b72c29d4605a196d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b72c29d4605a196d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b72c29d4605a196d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b72c29d4605a196d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b72c29d4605a196d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b72c29d4605a196d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b72c29d4605a196d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b72c29d4605a196d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b72c29d4605a196d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b72c29d4605a196d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b72c29d4605a196d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b72c29d4605a196d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b72c29d4605a196d)]
    fn rust_b72c29d4605a196d(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b72c29d4605a196d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b72c29d4605a196d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B72C29D4605A196D,
        GROUP_NAME,
        "count_rust_http_https_file_b72c29d4605a196d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b72c29d4605a196d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b72c29d4605a196d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b72c29d4605a196d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b72c29d4605a196d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b72c29d4605a196d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b72c29d4605a196d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b72c29d4605a196d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b72c29d4605a196d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b72c29d4605a196d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b72c29d4605a196d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b72c29d4605a196d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b72c29d4605a196d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b72c29d4605a196d)]
    fn reference_b72c29d4605a196d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b72c29d4605a196d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_742f763d4d0448d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_742F763D4D0448D8,
        GROUP_NAME,
        "count_python_a_z0_9_a_742f763d4d0448d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_742f763d4d0448d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_742f763d4d0448d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_742f763d4d0448d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_742f763d4d0448d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_742f763d4d0448d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_742f763d4d0448d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_742f763d4d0448d8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_742f763d4d0448d8)]
    #[bench::space_run(args = (8usize), setup = setup_native_742f763d4d0448d8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_742f763d4d0448d8)]
    #[bench::alternating(args = (10usize), setup = setup_native_742f763d4d0448d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_742f763d4d0448d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_742f763d4d0448d8)]
    fn native_742f763d4d0448d8(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_742f763d4d0448d8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_742f763d4d0448d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_742F763D4D0448D8,
        GROUP_NAME,
        "count_rust_a_z0_9_a_742f763d4d0448d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_742f763d4d0448d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_742f763d4d0448d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_742f763d4d0448d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_742f763d4d0448d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_742f763d4d0448d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_742f763d4d0448d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_742f763d4d0448d8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_742f763d4d0448d8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_742f763d4d0448d8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_742f763d4d0448d8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_742f763d4d0448d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_742f763d4d0448d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_742f763d4d0448d8)]
    fn rust_742f763d4d0448d8(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_742f763d4d0448d8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_742f763d4d0448d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_742F763D4D0448D8,
        GROUP_NAME,
        "count_rust_a_z0_9_a_742f763d4d0448d8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_742f763d4d0448d8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_742f763d4d0448d8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_742f763d4d0448d8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_742f763d4d0448d8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_742f763d4d0448d8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_742f763d4d0448d8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_742f763d4d0448d8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_742f763d4d0448d8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_742f763d4d0448d8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_742f763d4d0448d8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_742f763d4d0448d8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_742f763d4d0448d8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_742f763d4d0448d8)]
    fn reference_742f763d4d0448d8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_742f763d4d0448d8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f8215381033a0bb4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F8215381033A0BB4,
        GROUP_NAME,
        "count_python_a_za_z0_9_f8215381033a0bb4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f8215381033a0bb4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f8215381033a0bb4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f8215381033a0bb4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f8215381033a0bb4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f8215381033a0bb4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f8215381033a0bb4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f8215381033a0bb4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f8215381033a0bb4)]
    #[bench::space_run(args = (8usize), setup = setup_native_f8215381033a0bb4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f8215381033a0bb4)]
    #[bench::alternating(args = (10usize), setup = setup_native_f8215381033a0bb4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f8215381033a0bb4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f8215381033a0bb4)]
    fn native_f8215381033a0bb4(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f8215381033a0bb4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f8215381033a0bb4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F8215381033A0BB4,
        GROUP_NAME,
        "count_rust_a_za_z0_9_f8215381033a0bb4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f8215381033a0bb4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f8215381033a0bb4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f8215381033a0bb4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f8215381033a0bb4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f8215381033a0bb4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f8215381033a0bb4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f8215381033a0bb4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f8215381033a0bb4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f8215381033a0bb4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f8215381033a0bb4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f8215381033a0bb4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f8215381033a0bb4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f8215381033a0bb4)]
    fn rust_f8215381033a0bb4(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f8215381033a0bb4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f8215381033a0bb4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F8215381033A0BB4,
        GROUP_NAME,
        "count_rust_a_za_z0_9_f8215381033a0bb4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f8215381033a0bb4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f8215381033a0bb4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f8215381033a0bb4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f8215381033a0bb4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f8215381033a0bb4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f8215381033a0bb4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f8215381033a0bb4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f8215381033a0bb4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f8215381033a0bb4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f8215381033a0bb4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f8215381033a0bb4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f8215381033a0bb4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f8215381033a0bb4)]
    fn reference_f8215381033a0bb4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f8215381033a0bb4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8fc1bfaec3c41c6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8FC1BFAEC3C41C6D,
        GROUP_NAME,
        "count_python_a_za_z0_9_8fc1bfaec3c41c6d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8fc1bfaec3c41c6d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8fc1bfaec3c41c6d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8fc1bfaec3c41c6d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8fc1bfaec3c41c6d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8fc1bfaec3c41c6d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8fc1bfaec3c41c6d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8fc1bfaec3c41c6d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8fc1bfaec3c41c6d)]
    #[bench::space_run(args = (8usize), setup = setup_native_8fc1bfaec3c41c6d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8fc1bfaec3c41c6d)]
    #[bench::alternating(args = (10usize), setup = setup_native_8fc1bfaec3c41c6d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8fc1bfaec3c41c6d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8fc1bfaec3c41c6d)]
    fn native_8fc1bfaec3c41c6d(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8fc1bfaec3c41c6d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8fc1bfaec3c41c6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8FC1BFAEC3C41C6D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_8fc1bfaec3c41c6d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8fc1bfaec3c41c6d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8fc1bfaec3c41c6d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8fc1bfaec3c41c6d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8fc1bfaec3c41c6d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8fc1bfaec3c41c6d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8fc1bfaec3c41c6d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8fc1bfaec3c41c6d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8fc1bfaec3c41c6d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8fc1bfaec3c41c6d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8fc1bfaec3c41c6d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8fc1bfaec3c41c6d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8fc1bfaec3c41c6d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8fc1bfaec3c41c6d)]
    fn rust_8fc1bfaec3c41c6d(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8fc1bfaec3c41c6d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8fc1bfaec3c41c6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8FC1BFAEC3C41C6D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_8fc1bfaec3c41c6d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8fc1bfaec3c41c6d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8fc1bfaec3c41c6d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8fc1bfaec3c41c6d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8fc1bfaec3c41c6d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8fc1bfaec3c41c6d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8fc1bfaec3c41c6d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8fc1bfaec3c41c6d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8fc1bfaec3c41c6d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8fc1bfaec3c41c6d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8fc1bfaec3c41c6d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8fc1bfaec3c41c6d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8fc1bfaec3c41c6d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8fc1bfaec3c41c6d)]
    fn reference_8fc1bfaec3c41c6d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8fc1bfaec3c41c6d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e9bc3a0cd91d936a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E9BC3A0CD91D936A,
        GROUP_NAME,
        "count_python_www_youtube_com_youtu_e9bc3a0cd91d936a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e9bc3a0cd91d936a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e9bc3a0cd91d936a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e9bc3a0cd91d936a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e9bc3a0cd91d936a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e9bc3a0cd91d936a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e9bc3a0cd91d936a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e9bc3a0cd91d936a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e9bc3a0cd91d936a)]
    #[bench::space_run(args = (8usize), setup = setup_native_e9bc3a0cd91d936a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e9bc3a0cd91d936a)]
    #[bench::alternating(args = (10usize), setup = setup_native_e9bc3a0cd91d936a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e9bc3a0cd91d936a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e9bc3a0cd91d936a)]
    fn native_e9bc3a0cd91d936a(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e9bc3a0cd91d936a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e9bc3a0cd91d936a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E9BC3A0CD91D936A,
        GROUP_NAME,
        "count_rust_www_youtube_com_youtu_e9bc3a0cd91d936a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e9bc3a0cd91d936a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e9bc3a0cd91d936a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e9bc3a0cd91d936a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e9bc3a0cd91d936a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e9bc3a0cd91d936a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e9bc3a0cd91d936a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e9bc3a0cd91d936a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e9bc3a0cd91d936a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e9bc3a0cd91d936a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e9bc3a0cd91d936a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e9bc3a0cd91d936a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e9bc3a0cd91d936a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e9bc3a0cd91d936a)]
    fn rust_e9bc3a0cd91d936a(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e9bc3a0cd91d936a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e9bc3a0cd91d936a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E9BC3A0CD91D936A,
        GROUP_NAME,
        "count_rust_www_youtube_com_youtu_e9bc3a0cd91d936a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e9bc3a0cd91d936a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e9bc3a0cd91d936a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e9bc3a0cd91d936a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e9bc3a0cd91d936a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e9bc3a0cd91d936a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e9bc3a0cd91d936a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e9bc3a0cd91d936a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e9bc3a0cd91d936a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e9bc3a0cd91d936a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e9bc3a0cd91d936a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e9bc3a0cd91d936a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e9bc3a0cd91d936a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e9bc3a0cd91d936a)]
    fn reference_e9bc3a0cd91d936a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e9bc3a0cd91d936a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_abb874c1fa4672c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ABB874C1FA4672C2,
        GROUP_NAME,
        "count_python_head_reassemble_blocks_convs_abb874c1fa4672c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_abb874c1fa4672c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_abb874c1fa4672c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_abb874c1fa4672c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_abb874c1fa4672c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_abb874c1fa4672c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_abb874c1fa4672c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_abb874c1fa4672c2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_abb874c1fa4672c2)]
    #[bench::space_run(args = (8usize), setup = setup_native_abb874c1fa4672c2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_abb874c1fa4672c2)]
    #[bench::alternating(args = (10usize), setup = setup_native_abb874c1fa4672c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_abb874c1fa4672c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_abb874c1fa4672c2)]
    fn native_abb874c1fa4672c2(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_abb874c1fa4672c2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_abb874c1fa4672c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ABB874C1FA4672C2,
        GROUP_NAME,
        "count_rust_head_reassemble_blocks_convs_abb874c1fa4672c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_abb874c1fa4672c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_abb874c1fa4672c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_abb874c1fa4672c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_abb874c1fa4672c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_abb874c1fa4672c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_abb874c1fa4672c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_abb874c1fa4672c2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_abb874c1fa4672c2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_abb874c1fa4672c2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_abb874c1fa4672c2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_abb874c1fa4672c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_abb874c1fa4672c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_abb874c1fa4672c2)]
    fn rust_abb874c1fa4672c2(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_abb874c1fa4672c2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_abb874c1fa4672c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ABB874C1FA4672C2,
        GROUP_NAME,
        "count_rust_head_reassemble_blocks_convs_abb874c1fa4672c2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_abb874c1fa4672c2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_abb874c1fa4672c2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_abb874c1fa4672c2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_abb874c1fa4672c2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_abb874c1fa4672c2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_abb874c1fa4672c2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_abb874c1fa4672c2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_abb874c1fa4672c2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_abb874c1fa4672c2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_abb874c1fa4672c2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_abb874c1fa4672c2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_abb874c1fa4672c2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_abb874c1fa4672c2)]
    fn reference_abb874c1fa4672c2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_abb874c1fa4672c2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4af373578e8816e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4AF373578E8816E0,
        GROUP_NAME,
        "count_python_www_vk_com_ru_4af373578e8816e0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4af373578e8816e0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4af373578e8816e0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4af373578e8816e0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4af373578e8816e0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4af373578e8816e0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4af373578e8816e0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4af373578e8816e0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4af373578e8816e0)]
    #[bench::space_run(args = (8usize), setup = setup_native_4af373578e8816e0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4af373578e8816e0)]
    #[bench::alternating(args = (10usize), setup = setup_native_4af373578e8816e0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4af373578e8816e0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4af373578e8816e0)]
    fn native_4af373578e8816e0(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4af373578e8816e0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4af373578e8816e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4AF373578E8816E0,
        GROUP_NAME,
        "count_rust_www_vk_com_ru_4af373578e8816e0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4af373578e8816e0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4af373578e8816e0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4af373578e8816e0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4af373578e8816e0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4af373578e8816e0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4af373578e8816e0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4af373578e8816e0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4af373578e8816e0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4af373578e8816e0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4af373578e8816e0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4af373578e8816e0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4af373578e8816e0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4af373578e8816e0)]
    fn rust_4af373578e8816e0(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4af373578e8816e0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4af373578e8816e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4AF373578E8816E0,
        GROUP_NAME,
        "count_rust_www_vk_com_ru_4af373578e8816e0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4af373578e8816e0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4af373578e8816e0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4af373578e8816e0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4af373578e8816e0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4af373578e8816e0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4af373578e8816e0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4af373578e8816e0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4af373578e8816e0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4af373578e8816e0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4af373578e8816e0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4af373578e8816e0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4af373578e8816e0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4af373578e8816e0)]
    fn reference_4af373578e8816e0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4af373578e8816e0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9ad303817dc1ff64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9AD303817DC1FF64,
        GROUP_NAME,
        "count_python_www_m_web_ok_9ad303817dc1ff64"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9ad303817dc1ff64)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9ad303817dc1ff64)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9ad303817dc1ff64)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9ad303817dc1ff64)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9ad303817dc1ff64)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9ad303817dc1ff64)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9ad303817dc1ff64)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9ad303817dc1ff64)]
    #[bench::space_run(args = (8usize), setup = setup_native_9ad303817dc1ff64)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9ad303817dc1ff64)]
    #[bench::alternating(args = (10usize), setup = setup_native_9ad303817dc1ff64)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9ad303817dc1ff64)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9ad303817dc1ff64)]
    fn native_9ad303817dc1ff64(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9ad303817dc1ff64"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9ad303817dc1ff64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9AD303817DC1FF64,
        GROUP_NAME,
        "count_rust_www_m_web_ok_9ad303817dc1ff64"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9ad303817dc1ff64)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9ad303817dc1ff64)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9ad303817dc1ff64)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9ad303817dc1ff64)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9ad303817dc1ff64)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9ad303817dc1ff64)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9ad303817dc1ff64)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9ad303817dc1ff64)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9ad303817dc1ff64)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9ad303817dc1ff64)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9ad303817dc1ff64)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9ad303817dc1ff64)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9ad303817dc1ff64)]
    fn rust_9ad303817dc1ff64(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9ad303817dc1ff64"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9ad303817dc1ff64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9AD303817DC1FF64,
        GROUP_NAME,
        "count_rust_www_m_web_ok_9ad303817dc1ff64"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9ad303817dc1ff64)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9ad303817dc1ff64)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9ad303817dc1ff64)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9ad303817dc1ff64)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9ad303817dc1ff64)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9ad303817dc1ff64)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9ad303817dc1ff64)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9ad303817dc1ff64)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9ad303817dc1ff64)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9ad303817dc1ff64)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9ad303817dc1ff64)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9ad303817dc1ff64)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9ad303817dc1ff64)]
    fn reference_9ad303817dc1ff64(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9ad303817dc1ff64"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8ed068888e4895ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8ED068888E4895EE,
        GROUP_NAME,
        "count_python_0_2_pass_word_8ed068888e4895ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8ed068888e4895ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8ed068888e4895ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8ed068888e4895ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8ed068888e4895ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8ed068888e4895ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8ed068888e4895ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8ed068888e4895ee)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8ed068888e4895ee)]
    #[bench::space_run(args = (8usize), setup = setup_native_8ed068888e4895ee)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8ed068888e4895ee)]
    #[bench::alternating(args = (10usize), setup = setup_native_8ed068888e4895ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8ed068888e4895ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8ed068888e4895ee)]
    fn native_8ed068888e4895ee(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8ed068888e4895ee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8ed068888e4895ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8ED068888E4895EE,
        GROUP_NAME,
        "count_rust_0_2_pass_word_8ed068888e4895ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8ed068888e4895ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8ed068888e4895ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8ed068888e4895ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8ed068888e4895ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8ed068888e4895ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8ed068888e4895ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8ed068888e4895ee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8ed068888e4895ee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8ed068888e4895ee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8ed068888e4895ee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8ed068888e4895ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8ed068888e4895ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8ed068888e4895ee)]
    fn rust_8ed068888e4895ee(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8ed068888e4895ee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8ed068888e4895ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8ED068888E4895EE,
        GROUP_NAME,
        "count_rust_0_2_pass_word_8ed068888e4895ee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8ed068888e4895ee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8ed068888e4895ee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8ed068888e4895ee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8ed068888e4895ee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8ed068888e4895ee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8ed068888e4895ee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8ed068888e4895ee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8ed068888e4895ee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8ed068888e4895ee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8ed068888e4895ee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8ed068888e4895ee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8ed068888e4895ee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8ed068888e4895ee)]
    fn reference_8ed068888e4895ee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8ed068888e4895ee"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1d72d7657984790c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1D72D7657984790C,
        GROUP_NAME,
        "count_python_pattern_1d72d7657984790c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1d72d7657984790c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1d72d7657984790c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1d72d7657984790c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1d72d7657984790c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1d72d7657984790c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1d72d7657984790c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1d72d7657984790c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1d72d7657984790c)]
    #[bench::space_run(args = (8usize), setup = setup_native_1d72d7657984790c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1d72d7657984790c)]
    #[bench::alternating(args = (10usize), setup = setup_native_1d72d7657984790c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1d72d7657984790c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1d72d7657984790c)]
    fn native_1d72d7657984790c(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1d72d7657984790c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1d72d7657984790c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1D72D7657984790C,
        GROUP_NAME,
        "count_rust_pattern_1d72d7657984790c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1d72d7657984790c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1d72d7657984790c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1d72d7657984790c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1d72d7657984790c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1d72d7657984790c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1d72d7657984790c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1d72d7657984790c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1d72d7657984790c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1d72d7657984790c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1d72d7657984790c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1d72d7657984790c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1d72d7657984790c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1d72d7657984790c)]
    fn rust_1d72d7657984790c(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1d72d7657984790c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1d72d7657984790c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1D72D7657984790C,
        GROUP_NAME,
        "count_rust_pattern_1d72d7657984790c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1d72d7657984790c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1d72d7657984790c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1d72d7657984790c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1d72d7657984790c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1d72d7657984790c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1d72d7657984790c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1d72d7657984790c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1d72d7657984790c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1d72d7657984790c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1d72d7657984790c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1d72d7657984790c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1d72d7657984790c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1d72d7657984790c)]
    fn reference_1d72d7657984790c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1d72d7657984790c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d350d9e2acbbcddb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D350D9E2ACBBCDDB,
        GROUP_NAME,
        "count_python_llvm_g_cc_d350d9e2acbbcddb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d350d9e2acbbcddb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d350d9e2acbbcddb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d350d9e2acbbcddb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d350d9e2acbbcddb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d350d9e2acbbcddb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d350d9e2acbbcddb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d350d9e2acbbcddb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d350d9e2acbbcddb)]
    #[bench::space_run(args = (8usize), setup = setup_native_d350d9e2acbbcddb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d350d9e2acbbcddb)]
    #[bench::alternating(args = (10usize), setup = setup_native_d350d9e2acbbcddb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d350d9e2acbbcddb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d350d9e2acbbcddb)]
    fn native_d350d9e2acbbcddb(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d350d9e2acbbcddb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d350d9e2acbbcddb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D350D9E2ACBBCDDB,
        GROUP_NAME,
        "count_rust_llvm_g_cc_d350d9e2acbbcddb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d350d9e2acbbcddb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d350d9e2acbbcddb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d350d9e2acbbcddb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d350d9e2acbbcddb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d350d9e2acbbcddb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d350d9e2acbbcddb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d350d9e2acbbcddb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d350d9e2acbbcddb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d350d9e2acbbcddb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d350d9e2acbbcddb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d350d9e2acbbcddb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d350d9e2acbbcddb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d350d9e2acbbcddb)]
    fn rust_d350d9e2acbbcddb(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d350d9e2acbbcddb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d350d9e2acbbcddb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D350D9E2ACBBCDDB,
        GROUP_NAME,
        "count_rust_llvm_g_cc_d350d9e2acbbcddb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d350d9e2acbbcddb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d350d9e2acbbcddb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d350d9e2acbbcddb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d350d9e2acbbcddb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d350d9e2acbbcddb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d350d9e2acbbcddb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d350d9e2acbbcddb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d350d9e2acbbcddb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d350d9e2acbbcddb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d350d9e2acbbcddb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d350d9e2acbbcddb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d350d9e2acbbcddb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d350d9e2acbbcddb)]
    fn reference_d350d9e2acbbcddb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d350d9e2acbbcddb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_68e423e93e13fca3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_68E423E93E13FCA3,
        GROUP_NAME,
        "count_rust_attr_func_meth_68e423e93e13fca3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_68e423e93e13fca3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_68e423e93e13fca3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_68e423e93e13fca3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_68e423e93e13fca3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_68e423e93e13fca3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_68e423e93e13fca3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_68e423e93e13fca3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_68e423e93e13fca3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_68e423e93e13fca3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_68e423e93e13fca3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_68e423e93e13fca3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_68e423e93e13fca3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_68e423e93e13fca3)]
    fn rust_68e423e93e13fca3(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_68e423e93e13fca3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_68e423e93e13fca3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_68E423E93E13FCA3,
        GROUP_NAME,
        "count_rust_attr_func_meth_68e423e93e13fca3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_68e423e93e13fca3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_68e423e93e13fca3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_68e423e93e13fca3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_68e423e93e13fca3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_68e423e93e13fca3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_68e423e93e13fca3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_68e423e93e13fca3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_68e423e93e13fca3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_68e423e93e13fca3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_68e423e93e13fca3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_68e423e93e13fca3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_68e423e93e13fca3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_68e423e93e13fca3)]
    fn reference_68e423e93e13fca3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_68e423e93e13fca3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_507975d85b1bfdd8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_507975D85B1BFDD8,
        GROUP_NAME,
        "count_python_agent_avatars_0_9a_507975d85b1bfdd8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_507975d85b1bfdd8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_507975d85b1bfdd8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_507975d85b1bfdd8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_507975d85b1bfdd8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_507975d85b1bfdd8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_507975d85b1bfdd8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_507975d85b1bfdd8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_507975d85b1bfdd8)]
    #[bench::space_run(args = (8usize), setup = setup_native_507975d85b1bfdd8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_507975d85b1bfdd8)]
    #[bench::alternating(args = (10usize), setup = setup_native_507975d85b1bfdd8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_507975d85b1bfdd8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_507975d85b1bfdd8)]
    fn native_507975d85b1bfdd8(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_507975d85b1bfdd8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_507975d85b1bfdd8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_507975D85B1BFDD8,
        GROUP_NAME,
        "count_rust_agent_avatars_0_9a_507975d85b1bfdd8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_507975d85b1bfdd8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_507975d85b1bfdd8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_507975d85b1bfdd8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_507975d85b1bfdd8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_507975d85b1bfdd8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_507975d85b1bfdd8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_507975d85b1bfdd8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_507975d85b1bfdd8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_507975d85b1bfdd8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_507975d85b1bfdd8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_507975d85b1bfdd8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_507975d85b1bfdd8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_507975d85b1bfdd8)]
    fn rust_507975d85b1bfdd8(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_507975d85b1bfdd8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_507975d85b1bfdd8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_507975D85B1BFDD8,
        GROUP_NAME,
        "count_rust_agent_avatars_0_9a_507975d85b1bfdd8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_507975d85b1bfdd8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_507975d85b1bfdd8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_507975d85b1bfdd8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_507975d85b1bfdd8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_507975d85b1bfdd8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_507975d85b1bfdd8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_507975d85b1bfdd8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_507975d85b1bfdd8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_507975d85b1bfdd8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_507975d85b1bfdd8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_507975d85b1bfdd8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_507975d85b1bfdd8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_507975d85b1bfdd8)]
    fn reference_507975d85b1bfdd8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_507975d85b1bfdd8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1bdb60ff372e6560(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1BDB60FF372E6560,
        GROUP_NAME,
        "count_rust_http_https_1bdb60ff372e6560"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1bdb60ff372e6560)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1bdb60ff372e6560)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1bdb60ff372e6560)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1bdb60ff372e6560)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1bdb60ff372e6560)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1bdb60ff372e6560)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1bdb60ff372e6560)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1bdb60ff372e6560)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1bdb60ff372e6560)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1bdb60ff372e6560)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1bdb60ff372e6560)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1bdb60ff372e6560)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1bdb60ff372e6560)]
    fn rust_1bdb60ff372e6560(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1bdb60ff372e6560"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1bdb60ff372e6560(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1BDB60FF372E6560,
        GROUP_NAME,
        "count_rust_http_https_1bdb60ff372e6560"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1bdb60ff372e6560)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1bdb60ff372e6560)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1bdb60ff372e6560)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1bdb60ff372e6560)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1bdb60ff372e6560)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1bdb60ff372e6560)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1bdb60ff372e6560)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1bdb60ff372e6560)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1bdb60ff372e6560)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1bdb60ff372e6560)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1bdb60ff372e6560)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1bdb60ff372e6560)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1bdb60ff372e6560)]
    fn reference_1bdb60ff372e6560(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1bdb60ff372e6560"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ca18c81b7e60270e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CA18C81B7E60270E,
        GROUP_NAME,
        "count_rust_a_za_z_a_ca18c81b7e60270e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ca18c81b7e60270e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ca18c81b7e60270e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ca18c81b7e60270e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ca18c81b7e60270e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ca18c81b7e60270e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ca18c81b7e60270e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ca18c81b7e60270e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ca18c81b7e60270e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ca18c81b7e60270e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ca18c81b7e60270e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ca18c81b7e60270e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ca18c81b7e60270e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ca18c81b7e60270e)]
    fn rust_ca18c81b7e60270e(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ca18c81b7e60270e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca18c81b7e60270e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA18C81B7E60270E,
        GROUP_NAME,
        "count_rust_a_za_z_a_ca18c81b7e60270e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca18c81b7e60270e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca18c81b7e60270e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca18c81b7e60270e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca18c81b7e60270e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca18c81b7e60270e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca18c81b7e60270e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca18c81b7e60270e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca18c81b7e60270e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca18c81b7e60270e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca18c81b7e60270e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca18c81b7e60270e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca18c81b7e60270e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca18c81b7e60270e)]
    fn reference_ca18c81b7e60270e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca18c81b7e60270e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a08ded04f8423222(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A08DED04F8423222,
        GROUP_NAME,
        "count_python_a_za_z0_9_a08ded04f8423222"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a08ded04f8423222)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a08ded04f8423222)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a08ded04f8423222)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a08ded04f8423222)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a08ded04f8423222)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a08ded04f8423222)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a08ded04f8423222)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a08ded04f8423222)]
    #[bench::space_run(args = (8usize), setup = setup_native_a08ded04f8423222)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a08ded04f8423222)]
    #[bench::alternating(args = (10usize), setup = setup_native_a08ded04f8423222)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a08ded04f8423222)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a08ded04f8423222)]
    fn native_a08ded04f8423222(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a08ded04f8423222"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a08ded04f8423222(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A08DED04F8423222,
        GROUP_NAME,
        "count_rust_a_za_z0_9_a08ded04f8423222"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a08ded04f8423222)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a08ded04f8423222)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a08ded04f8423222)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a08ded04f8423222)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a08ded04f8423222)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a08ded04f8423222)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a08ded04f8423222)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a08ded04f8423222)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a08ded04f8423222)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a08ded04f8423222)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a08ded04f8423222)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a08ded04f8423222)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a08ded04f8423222)]
    fn rust_a08ded04f8423222(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a08ded04f8423222"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a08ded04f8423222(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A08DED04F8423222,
        GROUP_NAME,
        "count_rust_a_za_z0_9_a08ded04f8423222"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a08ded04f8423222)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a08ded04f8423222)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a08ded04f8423222)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a08ded04f8423222)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a08ded04f8423222)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a08ded04f8423222)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a08ded04f8423222)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a08ded04f8423222)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a08ded04f8423222)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a08ded04f8423222)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a08ded04f8423222)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a08ded04f8423222)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a08ded04f8423222)]
    fn reference_a08ded04f8423222(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a08ded04f8423222"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a49582e13bd73e7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A49582E13BD73E7A,
        GROUP_NAME,
        "count_rust_is_not_in_and_a49582e13bd73e7a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a49582e13bd73e7a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a49582e13bd73e7a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a49582e13bd73e7a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a49582e13bd73e7a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a49582e13bd73e7a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a49582e13bd73e7a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a49582e13bd73e7a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a49582e13bd73e7a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a49582e13bd73e7a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a49582e13bd73e7a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a49582e13bd73e7a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a49582e13bd73e7a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a49582e13bd73e7a)]
    fn rust_a49582e13bd73e7a(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a49582e13bd73e7a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a49582e13bd73e7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A49582E13BD73E7A,
        GROUP_NAME,
        "count_rust_is_not_in_and_a49582e13bd73e7a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a49582e13bd73e7a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a49582e13bd73e7a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a49582e13bd73e7a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a49582e13bd73e7a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a49582e13bd73e7a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a49582e13bd73e7a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a49582e13bd73e7a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a49582e13bd73e7a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a49582e13bd73e7a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a49582e13bd73e7a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a49582e13bd73e7a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a49582e13bd73e7a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a49582e13bd73e7a)]
    fn reference_a49582e13bd73e7a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a49582e13bd73e7a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9b2cfc29751da168(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9B2CFC29751DA168,
        GROUP_NAME,
        "count_python_0_1_9_0_9b2cfc29751da168"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9b2cfc29751da168)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9b2cfc29751da168)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9b2cfc29751da168)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9b2cfc29751da168)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9b2cfc29751da168)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9b2cfc29751da168)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9b2cfc29751da168)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9b2cfc29751da168)]
    #[bench::space_run(args = (8usize), setup = setup_native_9b2cfc29751da168)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9b2cfc29751da168)]
    #[bench::alternating(args = (10usize), setup = setup_native_9b2cfc29751da168)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9b2cfc29751da168)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9b2cfc29751da168)]
    fn native_9b2cfc29751da168(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9b2cfc29751da168"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9b2cfc29751da168(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9B2CFC29751DA168,
        GROUP_NAME,
        "count_rust_0_1_9_0_9b2cfc29751da168"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9b2cfc29751da168)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9b2cfc29751da168)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9b2cfc29751da168)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9b2cfc29751da168)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9b2cfc29751da168)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9b2cfc29751da168)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9b2cfc29751da168)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9b2cfc29751da168)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9b2cfc29751da168)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9b2cfc29751da168)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9b2cfc29751da168)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9b2cfc29751da168)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9b2cfc29751da168)]
    fn rust_9b2cfc29751da168(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9b2cfc29751da168"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9b2cfc29751da168(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9B2CFC29751DA168,
        GROUP_NAME,
        "count_rust_0_1_9_0_9b2cfc29751da168"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9b2cfc29751da168)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9b2cfc29751da168)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9b2cfc29751da168)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9b2cfc29751da168)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9b2cfc29751da168)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9b2cfc29751da168)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9b2cfc29751da168)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9b2cfc29751da168)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9b2cfc29751da168)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9b2cfc29751da168)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9b2cfc29751da168)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9b2cfc29751da168)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9b2cfc29751da168)]
    fn reference_9b2cfc29751da168(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9b2cfc29751da168"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fcf61dcd4f0aae71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FCF61DCD4F0AAE71, GROUP_NAME, "count_rust_sa_fcf61dcd4f0aae71")]
    #[bench::empty(args = (0usize), setup = setup_rust_fcf61dcd4f0aae71)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fcf61dcd4f0aae71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fcf61dcd4f0aae71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fcf61dcd4f0aae71)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fcf61dcd4f0aae71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fcf61dcd4f0aae71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fcf61dcd4f0aae71)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fcf61dcd4f0aae71)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fcf61dcd4f0aae71)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fcf61dcd4f0aae71)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fcf61dcd4f0aae71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fcf61dcd4f0aae71)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fcf61dcd4f0aae71)]
    fn rust_fcf61dcd4f0aae71(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fcf61dcd4f0aae71"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fcf61dcd4f0aae71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FCF61DCD4F0AAE71,
        GROUP_NAME,
        "count_rust_sa_fcf61dcd4f0aae71"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fcf61dcd4f0aae71)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fcf61dcd4f0aae71)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fcf61dcd4f0aae71)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fcf61dcd4f0aae71)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fcf61dcd4f0aae71)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fcf61dcd4f0aae71)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fcf61dcd4f0aae71)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fcf61dcd4f0aae71)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fcf61dcd4f0aae71)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fcf61dcd4f0aae71)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fcf61dcd4f0aae71)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fcf61dcd4f0aae71)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fcf61dcd4f0aae71)]
    fn reference_fcf61dcd4f0aae71(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fcf61dcd4f0aae71"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e9689c011753c6ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E9689C011753C6ED,
        GROUP_NAME,
        "count_python_deferred_immediate_e9689c011753c6ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e9689c011753c6ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e9689c011753c6ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e9689c011753c6ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e9689c011753c6ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e9689c011753c6ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e9689c011753c6ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e9689c011753c6ed)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e9689c011753c6ed)]
    #[bench::space_run(args = (8usize), setup = setup_native_e9689c011753c6ed)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e9689c011753c6ed)]
    #[bench::alternating(args = (10usize), setup = setup_native_e9689c011753c6ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e9689c011753c6ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e9689c011753c6ed)]
    fn native_e9689c011753c6ed(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e9689c011753c6ed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e9689c011753c6ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E9689C011753C6ED,
        GROUP_NAME,
        "count_rust_deferred_immediate_e9689c011753c6ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e9689c011753c6ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e9689c011753c6ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e9689c011753c6ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e9689c011753c6ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e9689c011753c6ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e9689c011753c6ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e9689c011753c6ed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e9689c011753c6ed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e9689c011753c6ed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e9689c011753c6ed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e9689c011753c6ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e9689c011753c6ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e9689c011753c6ed)]
    fn rust_e9689c011753c6ed(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e9689c011753c6ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e9689c011753c6ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E9689C011753C6ED,
        GROUP_NAME,
        "count_rust_deferred_immediate_e9689c011753c6ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e9689c011753c6ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e9689c011753c6ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e9689c011753c6ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e9689c011753c6ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e9689c011753c6ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e9689c011753c6ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e9689c011753c6ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e9689c011753c6ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e9689c011753c6ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e9689c011753c6ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e9689c011753c6ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e9689c011753c6ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e9689c011753c6ed)]
    fn reference_e9689c011753c6ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e9689c011753c6ed"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0ce912cd70f8417e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0CE912CD70F8417E,
        GROUP_NAME,
        "count_python_claude_gpt_a_z0_0ce912cd70f8417e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0ce912cd70f8417e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0ce912cd70f8417e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0ce912cd70f8417e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0ce912cd70f8417e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0ce912cd70f8417e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0ce912cd70f8417e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0ce912cd70f8417e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0ce912cd70f8417e)]
    #[bench::space_run(args = (8usize), setup = setup_native_0ce912cd70f8417e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0ce912cd70f8417e)]
    #[bench::alternating(args = (10usize), setup = setup_native_0ce912cd70f8417e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0ce912cd70f8417e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0ce912cd70f8417e)]
    fn native_0ce912cd70f8417e(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0ce912cd70f8417e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0ce912cd70f8417e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0CE912CD70F8417E,
        GROUP_NAME,
        "count_rust_claude_gpt_a_z0_0ce912cd70f8417e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0ce912cd70f8417e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0ce912cd70f8417e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0ce912cd70f8417e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0ce912cd70f8417e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0ce912cd70f8417e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0ce912cd70f8417e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0ce912cd70f8417e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0ce912cd70f8417e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0ce912cd70f8417e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0ce912cd70f8417e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0ce912cd70f8417e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0ce912cd70f8417e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0ce912cd70f8417e)]
    fn rust_0ce912cd70f8417e(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0ce912cd70f8417e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0ce912cd70f8417e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0CE912CD70F8417E,
        GROUP_NAME,
        "count_rust_claude_gpt_a_z0_0ce912cd70f8417e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0ce912cd70f8417e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0ce912cd70f8417e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0ce912cd70f8417e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0ce912cd70f8417e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0ce912cd70f8417e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0ce912cd70f8417e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0ce912cd70f8417e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0ce912cd70f8417e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0ce912cd70f8417e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0ce912cd70f8417e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0ce912cd70f8417e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0ce912cd70f8417e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0ce912cd70f8417e)]
    fn reference_0ce912cd70f8417e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0ce912cd70f8417e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0e428cb49ebef422(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0E428CB49EBEF422,
        GROUP_NAME,
        "count_rust_dpi_1010_dpi_1080_0e428cb49ebef422"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0e428cb49ebef422)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0e428cb49ebef422)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0e428cb49ebef422)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0e428cb49ebef422)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0e428cb49ebef422)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0e428cb49ebef422)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0e428cb49ebef422)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0e428cb49ebef422)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0e428cb49ebef422)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0e428cb49ebef422)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0e428cb49ebef422)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0e428cb49ebef422)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0e428cb49ebef422)]
    fn rust_0e428cb49ebef422(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0e428cb49ebef422"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0e428cb49ebef422(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0E428CB49EBEF422,
        GROUP_NAME,
        "count_rust_dpi_1010_dpi_1080_0e428cb49ebef422"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0e428cb49ebef422)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0e428cb49ebef422)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0e428cb49ebef422)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0e428cb49ebef422)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0e428cb49ebef422)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0e428cb49ebef422)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0e428cb49ebef422)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0e428cb49ebef422)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0e428cb49ebef422)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0e428cb49ebef422)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0e428cb49ebef422)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0e428cb49ebef422)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0e428cb49ebef422)]
    fn reference_0e428cb49ebef422(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0e428cb49ebef422"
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
                criterion::BenchmarkId::new(NATIVE_52896CF3F8DABECC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_52896cf3f8dabecc(regime);
                    bencher.iter(|| native_52896cf3f8dabecc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_52896CF3F8DABECC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_52896cf3f8dabecc(regime);
                    bencher.iter(|| rust_52896cf3f8dabecc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_52896CF3F8DABECC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_52896cf3f8dabecc(regime);
                    bencher.iter(|| reference_52896cf3f8dabecc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8DF141D77675A1C1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8df141d77675a1c1(regime);
                    bencher.iter(|| native_8df141d77675a1c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8DF141D77675A1C1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8df141d77675a1c1(regime);
                    bencher.iter(|| rust_8df141d77675a1c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8DF141D77675A1C1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8df141d77675a1c1(regime);
                    bencher.iter(|| reference_8df141d77675a1c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_85DDC1582D1EC5E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_85ddc1582d1ec5e4(regime);
                    bencher.iter(|| native_85ddc1582d1ec5e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_85DDC1582D1EC5E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_85ddc1582d1ec5e4(regime);
                    bencher.iter(|| rust_85ddc1582d1ec5e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_85DDC1582D1EC5E4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_85ddc1582d1ec5e4(regime);
                    bencher.iter(|| reference_85ddc1582d1ec5e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_48C6C12112DBDE98.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_48c6c12112dbde98(regime);
                    bencher.iter(|| native_48c6c12112dbde98(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_48C6C12112DBDE98.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_48c6c12112dbde98(regime);
                    bencher.iter(|| rust_48c6c12112dbde98(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_48C6C12112DBDE98.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_48c6c12112dbde98(regime);
                    bencher.iter(|| reference_48c6c12112dbde98(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5E158F2AB7E79B52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5e158f2ab7e79b52(regime);
                    bencher.iter(|| native_5e158f2ab7e79b52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5E158F2AB7E79B52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5e158f2ab7e79b52(regime);
                    bencher.iter(|| rust_5e158f2ab7e79b52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5E158F2AB7E79B52.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5e158f2ab7e79b52(regime);
                    bencher.iter(|| reference_5e158f2ab7e79b52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5EF77C91CACB10B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5ef77c91cacb10b6(regime);
                    bencher.iter(|| native_5ef77c91cacb10b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5EF77C91CACB10B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5ef77c91cacb10b6(regime);
                    bencher.iter(|| rust_5ef77c91cacb10b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5EF77C91CACB10B6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5ef77c91cacb10b6(regime);
                    bencher.iter(|| reference_5ef77c91cacb10b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_11A8A4A3B3CEC167.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_11a8a4a3b3cec167(regime);
                    bencher.iter(|| native_11a8a4a3b3cec167(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_11A8A4A3B3CEC167.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_11a8a4a3b3cec167(regime);
                    bencher.iter(|| rust_11a8a4a3b3cec167(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_11A8A4A3B3CEC167.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_11a8a4a3b3cec167(regime);
                    bencher.iter(|| reference_11a8a4a3b3cec167(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2C4DAB70791B297D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2c4dab70791b297d(regime);
                    bencher.iter(|| native_2c4dab70791b297d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2C4DAB70791B297D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2c4dab70791b297d(regime);
                    bencher.iter(|| rust_2c4dab70791b297d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2C4DAB70791B297D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2c4dab70791b297d(regime);
                    bencher.iter(|| reference_2c4dab70791b297d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8459A90651F58AC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8459a90651f58ac7(regime);
                    bencher.iter(|| native_8459a90651f58ac7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8459A90651F58AC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8459a90651f58ac7(regime);
                    bencher.iter(|| rust_8459a90651f58ac7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8459A90651F58AC7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8459a90651f58ac7(regime);
                    bencher.iter(|| reference_8459a90651f58ac7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_52D6B3F3B6D61DFF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_52d6b3f3b6d61dff(regime);
                    bencher.iter(|| native_52d6b3f3b6d61dff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_52D6B3F3B6D61DFF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_52d6b3f3b6d61dff(regime);
                    bencher.iter(|| rust_52d6b3f3b6d61dff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_52D6B3F3B6D61DFF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_52d6b3f3b6d61dff(regime);
                    bencher.iter(|| reference_52d6b3f3b6d61dff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B72C29D4605A196D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b72c29d4605a196d(regime);
                    bencher.iter(|| native_b72c29d4605a196d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B72C29D4605A196D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b72c29d4605a196d(regime);
                    bencher.iter(|| rust_b72c29d4605a196d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B72C29D4605A196D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b72c29d4605a196d(regime);
                    bencher.iter(|| reference_b72c29d4605a196d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_742F763D4D0448D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_742f763d4d0448d8(regime);
                    bencher.iter(|| native_742f763d4d0448d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_742F763D4D0448D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_742f763d4d0448d8(regime);
                    bencher.iter(|| rust_742f763d4d0448d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_742F763D4D0448D8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_742f763d4d0448d8(regime);
                    bencher.iter(|| reference_742f763d4d0448d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F8215381033A0BB4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f8215381033a0bb4(regime);
                    bencher.iter(|| native_f8215381033a0bb4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F8215381033A0BB4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f8215381033a0bb4(regime);
                    bencher.iter(|| rust_f8215381033a0bb4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F8215381033A0BB4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f8215381033a0bb4(regime);
                    bencher.iter(|| reference_f8215381033a0bb4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8FC1BFAEC3C41C6D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8fc1bfaec3c41c6d(regime);
                    bencher.iter(|| native_8fc1bfaec3c41c6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8FC1BFAEC3C41C6D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8fc1bfaec3c41c6d(regime);
                    bencher.iter(|| rust_8fc1bfaec3c41c6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8FC1BFAEC3C41C6D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8fc1bfaec3c41c6d(regime);
                    bencher.iter(|| reference_8fc1bfaec3c41c6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E9BC3A0CD91D936A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e9bc3a0cd91d936a(regime);
                    bencher.iter(|| native_e9bc3a0cd91d936a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E9BC3A0CD91D936A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e9bc3a0cd91d936a(regime);
                    bencher.iter(|| rust_e9bc3a0cd91d936a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E9BC3A0CD91D936A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e9bc3a0cd91d936a(regime);
                    bencher.iter(|| reference_e9bc3a0cd91d936a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ABB874C1FA4672C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_abb874c1fa4672c2(regime);
                    bencher.iter(|| native_abb874c1fa4672c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ABB874C1FA4672C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_abb874c1fa4672c2(regime);
                    bencher.iter(|| rust_abb874c1fa4672c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ABB874C1FA4672C2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_abb874c1fa4672c2(regime);
                    bencher.iter(|| reference_abb874c1fa4672c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4AF373578E8816E0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4af373578e8816e0(regime);
                    bencher.iter(|| native_4af373578e8816e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4AF373578E8816E0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4af373578e8816e0(regime);
                    bencher.iter(|| rust_4af373578e8816e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4AF373578E8816E0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4af373578e8816e0(regime);
                    bencher.iter(|| reference_4af373578e8816e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9AD303817DC1FF64.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9ad303817dc1ff64(regime);
                    bencher.iter(|| native_9ad303817dc1ff64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9AD303817DC1FF64.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9ad303817dc1ff64(regime);
                    bencher.iter(|| rust_9ad303817dc1ff64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9AD303817DC1FF64.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9ad303817dc1ff64(regime);
                    bencher.iter(|| reference_9ad303817dc1ff64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8ED068888E4895EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8ed068888e4895ee(regime);
                    bencher.iter(|| native_8ed068888e4895ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8ED068888E4895EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8ed068888e4895ee(regime);
                    bencher.iter(|| rust_8ed068888e4895ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8ED068888E4895EE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8ed068888e4895ee(regime);
                    bencher.iter(|| reference_8ed068888e4895ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1D72D7657984790C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1d72d7657984790c(regime);
                    bencher.iter(|| native_1d72d7657984790c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1D72D7657984790C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1d72d7657984790c(regime);
                    bencher.iter(|| rust_1d72d7657984790c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1D72D7657984790C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1d72d7657984790c(regime);
                    bencher.iter(|| reference_1d72d7657984790c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D350D9E2ACBBCDDB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d350d9e2acbbcddb(regime);
                    bencher.iter(|| native_d350d9e2acbbcddb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D350D9E2ACBBCDDB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d350d9e2acbbcddb(regime);
                    bencher.iter(|| rust_d350d9e2acbbcddb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D350D9E2ACBBCDDB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d350d9e2acbbcddb(regime);
                    bencher.iter(|| reference_d350d9e2acbbcddb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_68E423E93E13FCA3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_68e423e93e13fca3(regime);
                    bencher.iter(|| rust_68e423e93e13fca3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_68E423E93E13FCA3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_68e423e93e13fca3(regime);
                    bencher.iter(|| reference_68e423e93e13fca3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_507975D85B1BFDD8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_507975d85b1bfdd8(regime);
                    bencher.iter(|| native_507975d85b1bfdd8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_507975D85B1BFDD8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_507975d85b1bfdd8(regime);
                    bencher.iter(|| rust_507975d85b1bfdd8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_507975D85B1BFDD8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_507975d85b1bfdd8(regime);
                    bencher.iter(|| reference_507975d85b1bfdd8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1BDB60FF372E6560.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1bdb60ff372e6560(regime);
                    bencher.iter(|| rust_1bdb60ff372e6560(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1BDB60FF372E6560.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1bdb60ff372e6560(regime);
                    bencher.iter(|| reference_1bdb60ff372e6560(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CA18C81B7E60270E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ca18c81b7e60270e(regime);
                    bencher.iter(|| rust_ca18c81b7e60270e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA18C81B7E60270E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca18c81b7e60270e(regime);
                    bencher.iter(|| reference_ca18c81b7e60270e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A08DED04F8423222.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a08ded04f8423222(regime);
                    bencher.iter(|| native_a08ded04f8423222(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A08DED04F8423222.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a08ded04f8423222(regime);
                    bencher.iter(|| rust_a08ded04f8423222(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A08DED04F8423222.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a08ded04f8423222(regime);
                    bencher.iter(|| reference_a08ded04f8423222(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A49582E13BD73E7A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a49582e13bd73e7a(regime);
                    bencher.iter(|| rust_a49582e13bd73e7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A49582E13BD73E7A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a49582e13bd73e7a(regime);
                    bencher.iter(|| reference_a49582e13bd73e7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9B2CFC29751DA168.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9b2cfc29751da168(regime);
                    bencher.iter(|| native_9b2cfc29751da168(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9B2CFC29751DA168.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9b2cfc29751da168(regime);
                    bencher.iter(|| rust_9b2cfc29751da168(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9B2CFC29751DA168.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9b2cfc29751da168(regime);
                    bencher.iter(|| reference_9b2cfc29751da168(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FCF61DCD4F0AAE71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fcf61dcd4f0aae71(regime);
                    bencher.iter(|| rust_fcf61dcd4f0aae71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FCF61DCD4F0AAE71.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fcf61dcd4f0aae71(regime);
                    bencher.iter(|| reference_fcf61dcd4f0aae71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E9689C011753C6ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e9689c011753c6ed(regime);
                    bencher.iter(|| native_e9689c011753c6ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E9689C011753C6ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e9689c011753c6ed(regime);
                    bencher.iter(|| rust_e9689c011753c6ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E9689C011753C6ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e9689c011753c6ed(regime);
                    bencher.iter(|| reference_e9689c011753c6ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0CE912CD70F8417E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0ce912cd70f8417e(regime);
                    bencher.iter(|| native_0ce912cd70f8417e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0CE912CD70F8417E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0ce912cd70f8417e(regime);
                    bencher.iter(|| rust_0ce912cd70f8417e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0CE912CD70F8417E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0ce912cd70f8417e(regime);
                    bencher.iter(|| reference_0ce912cd70f8417e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0E428CB49EBEF422.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0e428cb49ebef422(regime);
                    bencher.iter(|| rust_0e428cb49ebef422(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0E428CB49EBEF422.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0e428cb49ebef422(regime);
                    bencher.iter(|| reference_0e428cb49ebef422(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_52896CF3F8DABECC , RUST_52896CF3F8DABECC , REFERENCE_52896CF3F8DABECC , NATIVE_8DF141D77675A1C1 , RUST_8DF141D77675A1C1 , REFERENCE_8DF141D77675A1C1 , NATIVE_85DDC1582D1EC5E4 , RUST_85DDC1582D1EC5E4 , REFERENCE_85DDC1582D1EC5E4 , NATIVE_48C6C12112DBDE98 , RUST_48C6C12112DBDE98 , REFERENCE_48C6C12112DBDE98 , NATIVE_5E158F2AB7E79B52 , RUST_5E158F2AB7E79B52 , REFERENCE_5E158F2AB7E79B52 , NATIVE_5EF77C91CACB10B6 , RUST_5EF77C91CACB10B6 , REFERENCE_5EF77C91CACB10B6 , NATIVE_11A8A4A3B3CEC167 , RUST_11A8A4A3B3CEC167 , REFERENCE_11A8A4A3B3CEC167 , NATIVE_2C4DAB70791B297D , RUST_2C4DAB70791B297D , REFERENCE_2C4DAB70791B297D , NATIVE_8459A90651F58AC7 , RUST_8459A90651F58AC7 , REFERENCE_8459A90651F58AC7 , NATIVE_52D6B3F3B6D61DFF , RUST_52D6B3F3B6D61DFF , REFERENCE_52D6B3F3B6D61DFF , NATIVE_B72C29D4605A196D , RUST_B72C29D4605A196D , REFERENCE_B72C29D4605A196D , NATIVE_742F763D4D0448D8 , RUST_742F763D4D0448D8 , REFERENCE_742F763D4D0448D8 , NATIVE_F8215381033A0BB4 , RUST_F8215381033A0BB4 , REFERENCE_F8215381033A0BB4 , NATIVE_8FC1BFAEC3C41C6D , RUST_8FC1BFAEC3C41C6D , REFERENCE_8FC1BFAEC3C41C6D , NATIVE_E9BC3A0CD91D936A , RUST_E9BC3A0CD91D936A , REFERENCE_E9BC3A0CD91D936A , NATIVE_ABB874C1FA4672C2 , RUST_ABB874C1FA4672C2 , REFERENCE_ABB874C1FA4672C2 , NATIVE_4AF373578E8816E0 , RUST_4AF373578E8816E0 , REFERENCE_4AF373578E8816E0 , NATIVE_9AD303817DC1FF64 , RUST_9AD303817DC1FF64 , REFERENCE_9AD303817DC1FF64 , NATIVE_8ED068888E4895EE , RUST_8ED068888E4895EE , REFERENCE_8ED068888E4895EE , NATIVE_1D72D7657984790C , RUST_1D72D7657984790C , REFERENCE_1D72D7657984790C , NATIVE_D350D9E2ACBBCDDB , RUST_D350D9E2ACBBCDDB , REFERENCE_D350D9E2ACBBCDDB , RUST_68E423E93E13FCA3 , REFERENCE_68E423E93E13FCA3 , NATIVE_507975D85B1BFDD8 , RUST_507975D85B1BFDD8 , REFERENCE_507975D85B1BFDD8 , RUST_1BDB60FF372E6560 , REFERENCE_1BDB60FF372E6560 , RUST_CA18C81B7E60270E , REFERENCE_CA18C81B7E60270E , NATIVE_A08DED04F8423222 , RUST_A08DED04F8423222 , REFERENCE_A08DED04F8423222 , RUST_A49582E13BD73E7A , REFERENCE_A49582E13BD73E7A , NATIVE_9B2CFC29751DA168 , RUST_9B2CFC29751DA168 , REFERENCE_9B2CFC29751DA168 , RUST_FCF61DCD4F0AAE71 , REFERENCE_FCF61DCD4F0AAE71 , NATIVE_E9689C011753C6ED , RUST_E9689C011753C6ED , REFERENCE_E9689C011753C6ED , NATIVE_0CE912CD70F8417E , RUST_0CE912CD70F8417E , REFERENCE_0CE912CD70F8417E , RUST_0E428CB49EBEF422 , REFERENCE_0E428CB49EBEF422] , } , } ,);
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
