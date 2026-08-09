//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_repeat_unicode_anchored_002";
regexity::regex!(Native0, "^(https://).*", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^(https://).*", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^(http://).*", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^(http://).*", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^[IWEF](\\d{6} \\d{2}:\\d{2}:\\d{2}\\.\\d{6}) ",
    dialect = Go
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^[IWEF](\\d{6} \\d{2}:\\d{2}:\\d{2}\\.\\d{6}) ",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^[+-](\\d{2}):(\\d{2})$", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^[+-](\\d{2}):(\\d{2})$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "(?is)^cast\\s*\\(.*\\s+as\\s+(\\w+)\\s*\\)$",
    dialect = Go
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "(?is)^cast\\s*\\(.*\\s+as\\s+(\\w+)\\s*\\)$",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "(?is)^CAST\\(_gj_sub_unboxed\\.value\\[(\\d+)\\]\\s+AS\\s+(.+?)\\)\\s+AS\\s+(.+)$",
    dialect = Go
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "(?is)^CAST\\(_gj_sub_unboxed\\.value\\[(\\d+)\\]\\s+AS\\s+(.+?)\\)\\s+AS\\s+(.+)$",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^[0-9].*", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^[0-9].*", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^[a-f0-9].*$", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^[a-f0-9].*$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^[.$]/([^@]+\\.ya?ml)$", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^[.$]/([^@]+\\.ya?ml)$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^[A-Za-z]:.*", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^[A-Za-z]:.*", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^[Ss]yncthing.*\\(.+ (\\w+)-(\\w+)\\)$",
    dialect = Go
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^[Ss]yncthing.*\\(.+ (\\w+)-(\\w+)\\)$",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^(disabled)+\\s([\\S]+)$", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^(disabled)+\\s([\\S]+)$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^(source)+\\s([\\S]+)\\s[{]{1}$", dialect = Go);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^(source)+\\s([\\S]+)\\s[{]{1}$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^[A-Za-z]+\\w*$", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^[A-Za-z]+\\w*$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^[a-zA-Z0-9-]+\\.[a-zA-Z0-9-]+.*$", dialect = Go);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^[a-zA-Z0-9-]+\\.[a-zA-Z0-9-]+.*$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "^[A-Za-z0-9_.\\-]+/[A-Za-z0-9_.\\-]+#\\d+$",
    dialect = Go
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "^[A-Za-z0-9_.\\-]+/[A-Za-z0-9_.\\-]+#\\d+$",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^\\s+([0-9A-Za-z]+)\\s*$", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^\\s+([0-9A-Za-z]+)\\s*$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "(?i)^[a-z-]+", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "(?i)^[a-z-]+", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^[MmLlHhVvCcSsQqTtAaZz0-9eE.,+\\-\\s]+$",
    dialect = Go
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^[MmLlHhVvCcSsQqTtAaZz0-9eE.,+\\-\\s]+$",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^[0-9+\\-/\\W]+$", dialect = Go);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^[0-9+\\-/\\W]+$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^\\w+$", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^\\w+$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^[a-zA-Z\\d\\-_]+$", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^[a-zA-Z\\d\\-_]+$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\A[\\w.-]+\\z", dialect = Go);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\A[\\w.-]+\\z", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^[^\\s#]+$", dialect = Go);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^[^\\s#]+$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^[\\pL]+$", dialect = Go);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^[\\pL]+$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^[\\w\\s:/.\\-]+$", dialect = Go);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^[\\w\\s:/.\\-]+$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^[a-zA-Z\\d_ :;.,\\\\/\"'?!(){}\\[\\]@<>=\\-+*#$&\\x60|~^%]+$",
    dialect = Go
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^[a-zA-Z\\d_ :;.,\\\\/\"'?!(){}\\[\\]@<>=\\-+*#$&\\x60|~^%]+$",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^[\\p{L}\\d@._-]+$", dialect = Go);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^[\\p{L}\\d@._-]+$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^[^\\pZ\\pC\\pS]+$", dialect = Go);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^[^\\pZ\\pC\\pS]+$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^[a-zA-ZÀ-ÿ\\s]+$", dialect = Go);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^[a-zA-ZÀ-ÿ\\s]+$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\A\\S+\\z", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\A\\S+\\z", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "\\A[-_+.\\w]+\\z", dialect = Go);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "\\A[-_+.\\w]+\\z", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 10162usize,
        id: "76e65b444b7dcbfb",
        pattern: "^(https://).*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/util/git/git.go",
        dialect: "go",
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
        index: 10159usize,
        id: "ecc7c30edd55e0a8",
        pattern: "^(http://).*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/util/git/git.go",
        dialect: "go",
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
        index: 16344usize,
        id: "388765d06ca4753f",
        pattern: "^[IWEF](\\d{6} \\d{2}:\\d{2}:\\d{2}\\.\\d{6}) ",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mend-detection-qa/go_cockroach/blob/98638417ccfb2d72ced99bc89cffe801ba3a1b72/pkg/cmd/roachtest/datadog/datadog.go#L72",
        dialect: "go",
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
        index: 16181usize,
        id: "cf295047b84cc207",
        pattern: "^[+-](\\d{2}):(\\d{2})$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/usememos/memos/blob/0e9e94e0e8758052ae8ee6cab4510a8266f1e32f/server/router/api/v1/attachment_media_metadata.go#L24",
        dialect: "go",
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
        index: 1633usize,
        id: "707f2be59d771b24",
        pattern: "(?is)^cast\\s*\\(.*\\s+as\\s+(\\w+)\\s*\\)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pocketbase/pocketbase/blob/bc8ffed4e7265a70a6e8de76c0b0b48b945e19ef/core/view.go",
        dialect: "go",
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
        index: 16599usize,
        id: "121031accc4c0250",
        pattern: "(?is)^CAST\\(_gj_sub_unboxed\\.value\\[(\\d+)\\]\\s+AS\\s+(.+?)\\)\\s+AS\\s+(.+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/dosco/graphjin/blob/338293d0ea5d629776a8ba02a23cbddb08ccc1cd/tests/hostedemu/redshift/translate.go#L374",
        dialect: "go",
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
        index: 16053usize,
        id: "0ff0f4133197aabf",
        pattern: "^[0-9].*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/jonhadfield/azwaf/blob/93677a2e762fd0cc44205d3eec6ed17e28ade9a2/policy/custom_rules.go#L591",
        dialect: "go",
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
        index: 16186usize,
        id: "b75ffa67ed9a448d",
        pattern: "^[a-f0-9].*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/prometheus/procfs/blob/c6dc763e8255afa46932e5e01a4961b538f423dc/proc_smaps.go#L31",
        dialect: "go",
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
        index: 11009usize,
        id: "3a030d4229e8de48",
        pattern: "^[.$]/([^@]+\\.ya?ml)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/actions/jobparser/uses.go",
        dialect: "go",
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
        index: 11196usize,
        id: "a91974a4556a91fd",
        pattern: "^[A-Za-z]:.*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ory/kratos/blob/b86338da04a040247a07f46100a86dcfb3875909/oryx/urlx/parse.go",
        dialect: "go",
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
        index: 11221usize,
        id: "04dd80669240bf7a",
        pattern: "^[Ss]yncthing.*\\(.+ (\\w+)-(\\w+)\\)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/cmd/infra/stupgrades/main.go",
        dialect: "go",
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
        index: 10130usize,
        id: "c8680aaea195f6b7",
        pattern: "^(disabled)+\\s([\\S]+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-delve/delve/blob/3b77598674c20a03bdfa41a5d0e3f42943d532ac/_fixtures/issue406.go",
        dialect: "go",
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
        index: 10257usize,
        id: "90dab952c918bc75",
        pattern: "^(source)+\\s([\\S]+)\\s[{]{1}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-delve/delve/blob/3b77598674c20a03bdfa41a5d0e3f42943d532ac/_fixtures/issue406.go",
        dialect: "go",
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
        index: 16501usize,
        id: "8095f7e8866c7265",
        pattern: "^[A-Za-z]+\\w*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tagumasa/vorpalstacks/blob/0cd52f38e8269f9a9c84da0ac2dc06b782f89dce/internal/services/aws/appsync/validators.go#L313",
        dialect: "go",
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
        index: 11492usize,
        id: "9f781e77b2eaf7d1",
        pattern: "^[a-zA-Z0-9-]+\\.[a-zA-Z0-9-]+.*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cli/cli/blob/cc831722b71c3fc1603e6473bd1d9da27c0605e5/pkg/cmd/attestation/verify/policy.go",
        dialect: "go",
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
        index: 16574usize,
        id: "09602f00a2543056",
        pattern: "^[A-Za-z0-9_.\\-]+/[A-Za-z0-9_.\\-]+#\\d+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Automaat/sybra/blob/6ebf5299729ebde8a21bc1169116dea61ed6e6a4/internal/umbrella/ground.go#L33",
        dialect: "go",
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
        index: 12259usize,
        id: "3f90bea28beedede",
        pattern: "^\\s+([0-9A-Za-z]+)\\s*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/util/sourceintegrity/gpg.go",
        dialect: "go",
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
        index: 1574usize,
        id: "32f21ba8679d90a6",
        pattern: "(?i)^[a-z-]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/junegunn/fzf/blob/f7ae439ff5b2f8298716d39783a546db793b0625/src/options.go",
        dialect: "go",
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
        index: 16678usize,
        id: "04c449d2dc96c0a3",
        pattern: "^[MmLlHhVvCcSsQqTtAaZz0-9eE.,+\\-\\s]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/qiangli/coreutils/blob/66d0660bb2d96a33290f07c22abd8937cc297309/pkg/webconsole/appmeta.go#L104",
        dialect: "go",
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
        index: 11019usize,
        id: "0afaa6b487e4552a",
        pattern: "^[0-9+\\-/\\W]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/projectdiscovery/nuclei/blob/84b464e6bdc2e9e964d4be19b1a603b2483f79fb/pkg/protocols/common/expressions/variables.go",
        dialect: "go",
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
        index: 12302usize,
        id: "33a82c203ccd43df",
        pattern: "^\\w+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/config/secret.go",
        dialect: "go",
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
        index: 11547usize,
        id: "39a9d516124805e2",
        pattern: "^[a-zA-Z\\d\\-_]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/traefik/traefik/blob/f2d0794417e4d06343e6e7c4722143f5b34bee45/pkg/provider/kubernetes/ingress-nginx/kubernetes.go",
        dialect: "go",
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
        index: 7123usize,
        id: "58baba8abaaa4935",
        pattern: "\\A[\\w.-]+\\z",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/packages/rubygems/metadata.go",
        dialect: "go",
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
        index: 11393usize,
        id: "656669caacc337a2",
        pattern: "^[^\\s#]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/models/asymkey/ssh_key_authorized_keys.go",
        dialect: "go",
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
        index: 11256usize,
        id: "6ed89546243201ea",
        pattern: "^[\\pL]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/references/references.go",
        dialect: "go",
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
        index: 11303usize,
        id: "7cc232bf65ce39fe",
        pattern: "^[\\w\\s:/.\\-]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/prometheus/prometheus/blob/439e705d3585fe6cdb0186ce1fb46130c08c5a1b/storage/remote/azuread/azuread.go",
        dialect: "go",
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
        index: 11548usize,
        id: "7dc8cfbc14a0cdc6",
        pattern: "^[a-zA-Z\\d_ :;.,\\\\/\"'?!(){}\\[\\]@<>=\\-+*#$&\\x60|~^%]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/traefik/traefik/blob/f2d0794417e4d06343e6e7c4722143f5b34bee45/pkg/provider/kubernetes/ingress-nginx/kubernetes.go",
        dialect: "go",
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
        index: 11260usize,
        id: "8a285d3e7e787256",
        pattern: "^[\\p{L}\\d@._-]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/lib/http/middleware.go",
        dialect: "go",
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
        index: 11387usize,
        id: "973ce8d836679ec0",
        pattern: "^[^\\pZ\\pC\\pS]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/open-telemetry/opentelemetry-collector/blob/6e4169a9935304a8722aff6b451b291cd1b721a6/component/identifiable.go",
        dialect: "go",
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
        index: 16479usize,
        id: "97fbd61934061da5",
        pattern: "^[a-zA-ZÀ-ÿ\\s]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/claudiovictors/kite/blob/3f3114a08e1db98b67c3d11c12402da5a14763e5/validation/validation.go#L461",
        dialect: "go",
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
        index: 7178usize,
        id: "9eb20867e05a950e",
        pattern: "\\A\\S+\\z",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/packages/chef/metadata.go",
        dialect: "go",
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
        index: 7100usize,
        id: "c83e49c98644b671",
        pattern: "\\A[-_+.\\w]+\\z",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/routers/api/packages/generic/generic.go",
        dialect: "go",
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
    fn setup_rust_76e65b444b7dcbfb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_76E65B444B7DCBFB, GROUP_NAME, "count_rust_https_76e65b444b7dcbfb")]
    #[bench::empty(args = (0usize), setup = setup_rust_76e65b444b7dcbfb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_76e65b444b7dcbfb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_76e65b444b7dcbfb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_76e65b444b7dcbfb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_76e65b444b7dcbfb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_76e65b444b7dcbfb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_76e65b444b7dcbfb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_76e65b444b7dcbfb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_76e65b444b7dcbfb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_76e65b444b7dcbfb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_76e65b444b7dcbfb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_76e65b444b7dcbfb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_76e65b444b7dcbfb)]
    fn rust_76e65b444b7dcbfb(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_76e65b444b7dcbfb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_76e65b444b7dcbfb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_76E65B444B7DCBFB,
        GROUP_NAME,
        "count_rust_https_76e65b444b7dcbfb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_76e65b444b7dcbfb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_76e65b444b7dcbfb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_76e65b444b7dcbfb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_76e65b444b7dcbfb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_76e65b444b7dcbfb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_76e65b444b7dcbfb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_76e65b444b7dcbfb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_76e65b444b7dcbfb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_76e65b444b7dcbfb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_76e65b444b7dcbfb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_76e65b444b7dcbfb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_76e65b444b7dcbfb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_76e65b444b7dcbfb)]
    fn reference_76e65b444b7dcbfb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_76e65b444b7dcbfb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ecc7c30edd55e0a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_ECC7C30EDD55E0A8, GROUP_NAME, "count_rust_http_ecc7c30edd55e0a8")]
    #[bench::empty(args = (0usize), setup = setup_rust_ecc7c30edd55e0a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ecc7c30edd55e0a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ecc7c30edd55e0a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ecc7c30edd55e0a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ecc7c30edd55e0a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ecc7c30edd55e0a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ecc7c30edd55e0a8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ecc7c30edd55e0a8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ecc7c30edd55e0a8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ecc7c30edd55e0a8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ecc7c30edd55e0a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ecc7c30edd55e0a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ecc7c30edd55e0a8)]
    fn rust_ecc7c30edd55e0a8(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ecc7c30edd55e0a8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ecc7c30edd55e0a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ECC7C30EDD55E0A8,
        GROUP_NAME,
        "count_rust_http_ecc7c30edd55e0a8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ecc7c30edd55e0a8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ecc7c30edd55e0a8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ecc7c30edd55e0a8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ecc7c30edd55e0a8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ecc7c30edd55e0a8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ecc7c30edd55e0a8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ecc7c30edd55e0a8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ecc7c30edd55e0a8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ecc7c30edd55e0a8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ecc7c30edd55e0a8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ecc7c30edd55e0a8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ecc7c30edd55e0a8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ecc7c30edd55e0a8)]
    fn reference_ecc7c30edd55e0a8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ecc7c30edd55e0a8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_388765d06ca4753f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_388765D06CA4753F,
        GROUP_NAME,
        "count_rust_iwef_d_6_d_388765d06ca4753f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_388765d06ca4753f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_388765d06ca4753f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_388765d06ca4753f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_388765d06ca4753f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_388765d06ca4753f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_388765d06ca4753f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_388765d06ca4753f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_388765d06ca4753f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_388765d06ca4753f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_388765d06ca4753f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_388765d06ca4753f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_388765d06ca4753f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_388765d06ca4753f)]
    fn rust_388765d06ca4753f(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_388765d06ca4753f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_388765d06ca4753f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_388765D06CA4753F,
        GROUP_NAME,
        "count_rust_iwef_d_6_d_388765d06ca4753f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_388765d06ca4753f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_388765d06ca4753f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_388765d06ca4753f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_388765d06ca4753f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_388765d06ca4753f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_388765d06ca4753f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_388765d06ca4753f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_388765d06ca4753f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_388765d06ca4753f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_388765d06ca4753f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_388765d06ca4753f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_388765d06ca4753f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_388765d06ca4753f)]
    fn reference_388765d06ca4753f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_388765d06ca4753f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf295047b84cc207(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CF295047B84CC207,
        GROUP_NAME,
        "count_rust_d_2_d_2_cf295047b84cc207"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cf295047b84cc207)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf295047b84cc207)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf295047b84cc207)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf295047b84cc207)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf295047b84cc207)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf295047b84cc207)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf295047b84cc207)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf295047b84cc207)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf295047b84cc207)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf295047b84cc207)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf295047b84cc207)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf295047b84cc207)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf295047b84cc207)]
    fn rust_cf295047b84cc207(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf295047b84cc207"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf295047b84cc207(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF295047B84CC207,
        GROUP_NAME,
        "count_rust_d_2_d_2_cf295047b84cc207"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf295047b84cc207)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf295047b84cc207)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf295047b84cc207)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf295047b84cc207)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf295047b84cc207)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf295047b84cc207)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf295047b84cc207)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf295047b84cc207)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf295047b84cc207)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf295047b84cc207)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf295047b84cc207)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf295047b84cc207)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf295047b84cc207)]
    fn reference_cf295047b84cc207(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf295047b84cc207"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_707f2be59d771b24(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_707F2BE59D771B24,
        GROUP_NAME,
        "count_rust_is_cast_s_s_707f2be59d771b24"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_707f2be59d771b24)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_707f2be59d771b24)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_707f2be59d771b24)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_707f2be59d771b24)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_707f2be59d771b24)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_707f2be59d771b24)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_707f2be59d771b24)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_707f2be59d771b24)]
    #[bench::space_run(args = (8usize), setup = setup_rust_707f2be59d771b24)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_707f2be59d771b24)]
    #[bench::alternating(args = (10usize), setup = setup_rust_707f2be59d771b24)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_707f2be59d771b24)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_707f2be59d771b24)]
    fn rust_707f2be59d771b24(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_707f2be59d771b24"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_707f2be59d771b24(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_707F2BE59D771B24,
        GROUP_NAME,
        "count_rust_is_cast_s_s_707f2be59d771b24"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_707f2be59d771b24)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_707f2be59d771b24)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_707f2be59d771b24)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_707f2be59d771b24)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_707f2be59d771b24)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_707f2be59d771b24)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_707f2be59d771b24)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_707f2be59d771b24)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_707f2be59d771b24)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_707f2be59d771b24)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_707f2be59d771b24)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_707f2be59d771b24)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_707f2be59d771b24)]
    fn reference_707f2be59d771b24(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_707f2be59d771b24"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_121031accc4c0250(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_121031ACCC4C0250,
        GROUP_NAME,
        "count_rust_is_cast_gj_sub_121031accc4c0250"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_121031accc4c0250)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_121031accc4c0250)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_121031accc4c0250)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_121031accc4c0250)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_121031accc4c0250)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_121031accc4c0250)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_121031accc4c0250)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_121031accc4c0250)]
    #[bench::space_run(args = (8usize), setup = setup_rust_121031accc4c0250)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_121031accc4c0250)]
    #[bench::alternating(args = (10usize), setup = setup_rust_121031accc4c0250)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_121031accc4c0250)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_121031accc4c0250)]
    fn rust_121031accc4c0250(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_121031accc4c0250"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_121031accc4c0250(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_121031ACCC4C0250,
        GROUP_NAME,
        "count_rust_is_cast_gj_sub_121031accc4c0250"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_121031accc4c0250)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_121031accc4c0250)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_121031accc4c0250)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_121031accc4c0250)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_121031accc4c0250)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_121031accc4c0250)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_121031accc4c0250)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_121031accc4c0250)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_121031accc4c0250)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_121031accc4c0250)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_121031accc4c0250)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_121031accc4c0250)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_121031accc4c0250)]
    fn reference_121031accc4c0250(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_121031accc4c0250"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0ff0f4133197aabf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0FF0F4133197AABF, GROUP_NAME, "count_rust_0_9_0ff0f4133197aabf")]
    #[bench::empty(args = (0usize), setup = setup_rust_0ff0f4133197aabf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0ff0f4133197aabf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0ff0f4133197aabf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0ff0f4133197aabf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0ff0f4133197aabf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0ff0f4133197aabf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0ff0f4133197aabf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0ff0f4133197aabf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0ff0f4133197aabf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0ff0f4133197aabf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0ff0f4133197aabf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0ff0f4133197aabf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0ff0f4133197aabf)]
    fn rust_0ff0f4133197aabf(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0ff0f4133197aabf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0ff0f4133197aabf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0FF0F4133197AABF,
        GROUP_NAME,
        "count_rust_0_9_0ff0f4133197aabf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0ff0f4133197aabf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0ff0f4133197aabf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0ff0f4133197aabf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0ff0f4133197aabf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0ff0f4133197aabf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0ff0f4133197aabf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0ff0f4133197aabf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0ff0f4133197aabf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0ff0f4133197aabf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0ff0f4133197aabf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0ff0f4133197aabf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0ff0f4133197aabf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0ff0f4133197aabf)]
    fn reference_0ff0f4133197aabf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0ff0f4133197aabf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b75ffa67ed9a448d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B75FFA67ED9A448D,
        GROUP_NAME,
        "count_rust_a_f0_9_b75ffa67ed9a448d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b75ffa67ed9a448d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b75ffa67ed9a448d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b75ffa67ed9a448d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b75ffa67ed9a448d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b75ffa67ed9a448d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b75ffa67ed9a448d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b75ffa67ed9a448d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b75ffa67ed9a448d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b75ffa67ed9a448d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b75ffa67ed9a448d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b75ffa67ed9a448d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b75ffa67ed9a448d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b75ffa67ed9a448d)]
    fn rust_b75ffa67ed9a448d(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b75ffa67ed9a448d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b75ffa67ed9a448d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B75FFA67ED9A448D,
        GROUP_NAME,
        "count_rust_a_f0_9_b75ffa67ed9a448d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b75ffa67ed9a448d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b75ffa67ed9a448d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b75ffa67ed9a448d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b75ffa67ed9a448d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b75ffa67ed9a448d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b75ffa67ed9a448d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b75ffa67ed9a448d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b75ffa67ed9a448d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b75ffa67ed9a448d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b75ffa67ed9a448d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b75ffa67ed9a448d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b75ffa67ed9a448d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b75ffa67ed9a448d)]
    fn reference_b75ffa67ed9a448d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b75ffa67ed9a448d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3a030d4229e8de48(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3A030D4229E8DE48, GROUP_NAME, "count_rust_ya_ml_3a030d4229e8de48")]
    #[bench::empty(args = (0usize), setup = setup_rust_3a030d4229e8de48)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3a030d4229e8de48)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3a030d4229e8de48)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3a030d4229e8de48)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3a030d4229e8de48)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3a030d4229e8de48)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3a030d4229e8de48)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3a030d4229e8de48)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3a030d4229e8de48)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3a030d4229e8de48)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3a030d4229e8de48)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3a030d4229e8de48)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3a030d4229e8de48)]
    fn rust_3a030d4229e8de48(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3a030d4229e8de48"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3a030d4229e8de48(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3A030D4229E8DE48,
        GROUP_NAME,
        "count_rust_ya_ml_3a030d4229e8de48"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3a030d4229e8de48)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3a030d4229e8de48)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3a030d4229e8de48)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3a030d4229e8de48)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3a030d4229e8de48)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3a030d4229e8de48)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3a030d4229e8de48)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3a030d4229e8de48)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3a030d4229e8de48)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3a030d4229e8de48)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3a030d4229e8de48)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3a030d4229e8de48)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3a030d4229e8de48)]
    fn reference_3a030d4229e8de48(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3a030d4229e8de48"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a91974a4556a91fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A91974A4556A91FD,
        GROUP_NAME,
        "count_rust_a_za_z_a91974a4556a91fd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a91974a4556a91fd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a91974a4556a91fd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a91974a4556a91fd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a91974a4556a91fd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a91974a4556a91fd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a91974a4556a91fd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a91974a4556a91fd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a91974a4556a91fd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a91974a4556a91fd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a91974a4556a91fd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a91974a4556a91fd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a91974a4556a91fd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a91974a4556a91fd)]
    fn rust_a91974a4556a91fd(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a91974a4556a91fd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a91974a4556a91fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A91974A4556A91FD,
        GROUP_NAME,
        "count_rust_a_za_z_a91974a4556a91fd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a91974a4556a91fd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a91974a4556a91fd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a91974a4556a91fd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a91974a4556a91fd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a91974a4556a91fd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a91974a4556a91fd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a91974a4556a91fd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a91974a4556a91fd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a91974a4556a91fd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a91974a4556a91fd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a91974a4556a91fd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a91974a4556a91fd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a91974a4556a91fd)]
    fn reference_a91974a4556a91fd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a91974a4556a91fd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_04dd80669240bf7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_04DD80669240BF7A,
        GROUP_NAME,
        "count_rust_ss_yncthing_w_w_04dd80669240bf7a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_04dd80669240bf7a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_04dd80669240bf7a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_04dd80669240bf7a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_04dd80669240bf7a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_04dd80669240bf7a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_04dd80669240bf7a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_04dd80669240bf7a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_04dd80669240bf7a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_04dd80669240bf7a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_04dd80669240bf7a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_04dd80669240bf7a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_04dd80669240bf7a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_04dd80669240bf7a)]
    fn rust_04dd80669240bf7a(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_04dd80669240bf7a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_04dd80669240bf7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_04DD80669240BF7A,
        GROUP_NAME,
        "count_rust_ss_yncthing_w_w_04dd80669240bf7a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_04dd80669240bf7a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_04dd80669240bf7a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_04dd80669240bf7a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_04dd80669240bf7a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_04dd80669240bf7a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_04dd80669240bf7a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_04dd80669240bf7a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_04dd80669240bf7a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_04dd80669240bf7a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_04dd80669240bf7a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_04dd80669240bf7a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_04dd80669240bf7a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_04dd80669240bf7a)]
    fn reference_04dd80669240bf7a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_04dd80669240bf7a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c8680aaea195f6b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C8680AAEA195F6B7,
        GROUP_NAME,
        "count_rust_disabled_s_s_c8680aaea195f6b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c8680aaea195f6b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c8680aaea195f6b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c8680aaea195f6b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c8680aaea195f6b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c8680aaea195f6b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c8680aaea195f6b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c8680aaea195f6b7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c8680aaea195f6b7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c8680aaea195f6b7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c8680aaea195f6b7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c8680aaea195f6b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c8680aaea195f6b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c8680aaea195f6b7)]
    fn rust_c8680aaea195f6b7(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c8680aaea195f6b7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c8680aaea195f6b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C8680AAEA195F6B7,
        GROUP_NAME,
        "count_rust_disabled_s_s_c8680aaea195f6b7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c8680aaea195f6b7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c8680aaea195f6b7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c8680aaea195f6b7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c8680aaea195f6b7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c8680aaea195f6b7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c8680aaea195f6b7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c8680aaea195f6b7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c8680aaea195f6b7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c8680aaea195f6b7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c8680aaea195f6b7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c8680aaea195f6b7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c8680aaea195f6b7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c8680aaea195f6b7)]
    fn reference_c8680aaea195f6b7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c8680aaea195f6b7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_90dab952c918bc75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_90DAB952C918BC75,
        GROUP_NAME,
        "count_rust_source_s_s_s_90dab952c918bc75"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_90dab952c918bc75)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_90dab952c918bc75)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_90dab952c918bc75)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_90dab952c918bc75)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_90dab952c918bc75)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_90dab952c918bc75)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_90dab952c918bc75)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_90dab952c918bc75)]
    #[bench::space_run(args = (8usize), setup = setup_rust_90dab952c918bc75)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_90dab952c918bc75)]
    #[bench::alternating(args = (10usize), setup = setup_rust_90dab952c918bc75)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_90dab952c918bc75)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_90dab952c918bc75)]
    fn rust_90dab952c918bc75(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_90dab952c918bc75"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_90dab952c918bc75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_90DAB952C918BC75,
        GROUP_NAME,
        "count_rust_source_s_s_s_90dab952c918bc75"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_90dab952c918bc75)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_90dab952c918bc75)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_90dab952c918bc75)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_90dab952c918bc75)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_90dab952c918bc75)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_90dab952c918bc75)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_90dab952c918bc75)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_90dab952c918bc75)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_90dab952c918bc75)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_90dab952c918bc75)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_90dab952c918bc75)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_90dab952c918bc75)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_90dab952c918bc75)]
    fn reference_90dab952c918bc75(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_90dab952c918bc75"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8095f7e8866c7265(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8095F7E8866C7265,
        GROUP_NAME,
        "count_rust_a_za_z_w_8095f7e8866c7265"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8095f7e8866c7265)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8095f7e8866c7265)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8095f7e8866c7265)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8095f7e8866c7265)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8095f7e8866c7265)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8095f7e8866c7265)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8095f7e8866c7265)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8095f7e8866c7265)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8095f7e8866c7265)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8095f7e8866c7265)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8095f7e8866c7265)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8095f7e8866c7265)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8095f7e8866c7265)]
    fn rust_8095f7e8866c7265(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8095f7e8866c7265"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8095f7e8866c7265(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8095F7E8866C7265,
        GROUP_NAME,
        "count_rust_a_za_z_w_8095f7e8866c7265"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8095f7e8866c7265)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8095f7e8866c7265)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8095f7e8866c7265)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8095f7e8866c7265)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8095f7e8866c7265)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8095f7e8866c7265)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8095f7e8866c7265)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8095f7e8866c7265)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8095f7e8866c7265)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8095f7e8866c7265)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8095f7e8866c7265)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8095f7e8866c7265)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8095f7e8866c7265)]
    fn reference_8095f7e8866c7265(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8095f7e8866c7265"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9f781e77b2eaf7d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9F781E77B2EAF7D1,
        GROUP_NAME,
        "count_rust_a_za_z0_9_9f781e77b2eaf7d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9f781e77b2eaf7d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9f781e77b2eaf7d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9f781e77b2eaf7d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9f781e77b2eaf7d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9f781e77b2eaf7d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9f781e77b2eaf7d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9f781e77b2eaf7d1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9f781e77b2eaf7d1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9f781e77b2eaf7d1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9f781e77b2eaf7d1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9f781e77b2eaf7d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9f781e77b2eaf7d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9f781e77b2eaf7d1)]
    fn rust_9f781e77b2eaf7d1(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9f781e77b2eaf7d1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9f781e77b2eaf7d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9F781E77B2EAF7D1,
        GROUP_NAME,
        "count_rust_a_za_z0_9_9f781e77b2eaf7d1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9f781e77b2eaf7d1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9f781e77b2eaf7d1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9f781e77b2eaf7d1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9f781e77b2eaf7d1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9f781e77b2eaf7d1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9f781e77b2eaf7d1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9f781e77b2eaf7d1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9f781e77b2eaf7d1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9f781e77b2eaf7d1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9f781e77b2eaf7d1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9f781e77b2eaf7d1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9f781e77b2eaf7d1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9f781e77b2eaf7d1)]
    fn reference_9f781e77b2eaf7d1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9f781e77b2eaf7d1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09602f00a2543056(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_09602F00A2543056,
        GROUP_NAME,
        "count_rust_a_za_z0_9_09602f00a2543056"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_09602f00a2543056)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09602f00a2543056)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09602f00a2543056)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09602f00a2543056)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09602f00a2543056)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09602f00a2543056)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09602f00a2543056)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09602f00a2543056)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09602f00a2543056)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09602f00a2543056)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09602f00a2543056)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09602f00a2543056)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09602f00a2543056)]
    fn rust_09602f00a2543056(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09602f00a2543056"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09602f00a2543056(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09602F00A2543056,
        GROUP_NAME,
        "count_rust_a_za_z0_9_09602f00a2543056"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09602f00a2543056)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09602f00a2543056)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09602f00a2543056)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09602f00a2543056)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09602f00a2543056)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09602f00a2543056)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09602f00a2543056)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09602f00a2543056)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09602f00a2543056)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09602f00a2543056)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09602f00a2543056)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09602f00a2543056)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09602f00a2543056)]
    fn reference_09602f00a2543056(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09602f00a2543056"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3f90bea28beedede(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3F90BEA28BEEDEDE,
        GROUP_NAME,
        "count_rust_s_0_9a_za_3f90bea28beedede"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3f90bea28beedede)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3f90bea28beedede)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3f90bea28beedede)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3f90bea28beedede)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3f90bea28beedede)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3f90bea28beedede)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3f90bea28beedede)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3f90bea28beedede)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3f90bea28beedede)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3f90bea28beedede)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3f90bea28beedede)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3f90bea28beedede)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3f90bea28beedede)]
    fn rust_3f90bea28beedede(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3f90bea28beedede"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3f90bea28beedede(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3F90BEA28BEEDEDE,
        GROUP_NAME,
        "count_rust_s_0_9a_za_3f90bea28beedede"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3f90bea28beedede)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3f90bea28beedede)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3f90bea28beedede)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3f90bea28beedede)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3f90bea28beedede)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3f90bea28beedede)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3f90bea28beedede)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3f90bea28beedede)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3f90bea28beedede)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3f90bea28beedede)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3f90bea28beedede)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3f90bea28beedede)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3f90bea28beedede)]
    fn reference_3f90bea28beedede(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3f90bea28beedede"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_32f21ba8679d90a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_32F21BA8679D90A6, GROUP_NAME, "count_rust_i_a_z_32f21ba8679d90a6")]
    #[bench::empty(args = (0usize), setup = setup_rust_32f21ba8679d90a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_32f21ba8679d90a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_32f21ba8679d90a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_32f21ba8679d90a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_32f21ba8679d90a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_32f21ba8679d90a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_32f21ba8679d90a6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_32f21ba8679d90a6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_32f21ba8679d90a6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_32f21ba8679d90a6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_32f21ba8679d90a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_32f21ba8679d90a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_32f21ba8679d90a6)]
    fn rust_32f21ba8679d90a6(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_32f21ba8679d90a6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_32f21ba8679d90a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_32F21BA8679D90A6,
        GROUP_NAME,
        "count_rust_i_a_z_32f21ba8679d90a6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_32f21ba8679d90a6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_32f21ba8679d90a6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_32f21ba8679d90a6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_32f21ba8679d90a6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_32f21ba8679d90a6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_32f21ba8679d90a6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_32f21ba8679d90a6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_32f21ba8679d90a6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_32f21ba8679d90a6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_32f21ba8679d90a6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_32f21ba8679d90a6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_32f21ba8679d90a6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_32f21ba8679d90a6)]
    fn reference_32f21ba8679d90a6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_32f21ba8679d90a6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_04c449d2dc96c0a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_04C449D2DC96C0A3,
        GROUP_NAME,
        "count_rust_mmllhhvvccssqqttaazz0_9ee_s_04c449d2dc96c0a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_04c449d2dc96c0a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_04c449d2dc96c0a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_04c449d2dc96c0a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_04c449d2dc96c0a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_04c449d2dc96c0a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_04c449d2dc96c0a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_04c449d2dc96c0a3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_04c449d2dc96c0a3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_04c449d2dc96c0a3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_04c449d2dc96c0a3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_04c449d2dc96c0a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_04c449d2dc96c0a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_04c449d2dc96c0a3)]
    fn rust_04c449d2dc96c0a3(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_04c449d2dc96c0a3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_04c449d2dc96c0a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_04C449D2DC96C0A3,
        GROUP_NAME,
        "count_rust_mmllhhvvccssqqttaazz0_9ee_s_04c449d2dc96c0a3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_04c449d2dc96c0a3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_04c449d2dc96c0a3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_04c449d2dc96c0a3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_04c449d2dc96c0a3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_04c449d2dc96c0a3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_04c449d2dc96c0a3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_04c449d2dc96c0a3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_04c449d2dc96c0a3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_04c449d2dc96c0a3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_04c449d2dc96c0a3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_04c449d2dc96c0a3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_04c449d2dc96c0a3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_04c449d2dc96c0a3)]
    fn reference_04c449d2dc96c0a3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_04c449d2dc96c0a3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0afaa6b487e4552a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0AFAA6B487E4552A, GROUP_NAME, "count_rust_0_9_w_0afaa6b487e4552a")]
    #[bench::empty(args = (0usize), setup = setup_rust_0afaa6b487e4552a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0afaa6b487e4552a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0afaa6b487e4552a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0afaa6b487e4552a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0afaa6b487e4552a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0afaa6b487e4552a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0afaa6b487e4552a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0afaa6b487e4552a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0afaa6b487e4552a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0afaa6b487e4552a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0afaa6b487e4552a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0afaa6b487e4552a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0afaa6b487e4552a)]
    fn rust_0afaa6b487e4552a(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0afaa6b487e4552a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0afaa6b487e4552a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0AFAA6B487E4552A,
        GROUP_NAME,
        "count_rust_0_9_w_0afaa6b487e4552a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0afaa6b487e4552a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0afaa6b487e4552a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0afaa6b487e4552a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0afaa6b487e4552a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0afaa6b487e4552a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0afaa6b487e4552a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0afaa6b487e4552a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0afaa6b487e4552a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0afaa6b487e4552a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0afaa6b487e4552a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0afaa6b487e4552a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0afaa6b487e4552a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0afaa6b487e4552a)]
    fn reference_0afaa6b487e4552a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0afaa6b487e4552a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_33a82c203ccd43df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_33A82C203CCD43DF, GROUP_NAME, "count_rust_w_33a82c203ccd43df")]
    #[bench::empty(args = (0usize), setup = setup_rust_33a82c203ccd43df)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_33a82c203ccd43df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_33a82c203ccd43df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_33a82c203ccd43df)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_33a82c203ccd43df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_33a82c203ccd43df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_33a82c203ccd43df)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_33a82c203ccd43df)]
    #[bench::space_run(args = (8usize), setup = setup_rust_33a82c203ccd43df)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_33a82c203ccd43df)]
    #[bench::alternating(args = (10usize), setup = setup_rust_33a82c203ccd43df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_33a82c203ccd43df)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_33a82c203ccd43df)]
    fn rust_33a82c203ccd43df(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_33a82c203ccd43df"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_33a82c203ccd43df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_33A82C203CCD43DF,
        GROUP_NAME,
        "count_rust_w_33a82c203ccd43df"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_33a82c203ccd43df)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_33a82c203ccd43df)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_33a82c203ccd43df)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_33a82c203ccd43df)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_33a82c203ccd43df)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_33a82c203ccd43df)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_33a82c203ccd43df)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_33a82c203ccd43df)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_33a82c203ccd43df)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_33a82c203ccd43df)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_33a82c203ccd43df)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_33a82c203ccd43df)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_33a82c203ccd43df)]
    fn reference_33a82c203ccd43df(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_33a82c203ccd43df"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_39a9d516124805e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_39A9D516124805E2,
        GROUP_NAME,
        "count_rust_a_za_z_d_39a9d516124805e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_39a9d516124805e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_39a9d516124805e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_39a9d516124805e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_39a9d516124805e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_39a9d516124805e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_39a9d516124805e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_39a9d516124805e2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_39a9d516124805e2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_39a9d516124805e2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_39a9d516124805e2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_39a9d516124805e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_39a9d516124805e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_39a9d516124805e2)]
    fn rust_39a9d516124805e2(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_39a9d516124805e2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_39a9d516124805e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_39A9D516124805E2,
        GROUP_NAME,
        "count_rust_a_za_z_d_39a9d516124805e2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_39a9d516124805e2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_39a9d516124805e2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_39a9d516124805e2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_39a9d516124805e2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_39a9d516124805e2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_39a9d516124805e2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_39a9d516124805e2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_39a9d516124805e2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_39a9d516124805e2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_39a9d516124805e2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_39a9d516124805e2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_39a9d516124805e2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_39a9d516124805e2)]
    fn reference_39a9d516124805e2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_39a9d516124805e2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_58baba8abaaa4935(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_58BABA8ABAAA4935, GROUP_NAME, "count_rust_a_w_z_58baba8abaaa4935")]
    #[bench::empty(args = (0usize), setup = setup_rust_58baba8abaaa4935)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_58baba8abaaa4935)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_58baba8abaaa4935)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_58baba8abaaa4935)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_58baba8abaaa4935)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_58baba8abaaa4935)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_58baba8abaaa4935)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_58baba8abaaa4935)]
    #[bench::space_run(args = (8usize), setup = setup_rust_58baba8abaaa4935)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_58baba8abaaa4935)]
    #[bench::alternating(args = (10usize), setup = setup_rust_58baba8abaaa4935)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_58baba8abaaa4935)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_58baba8abaaa4935)]
    fn rust_58baba8abaaa4935(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_58baba8abaaa4935"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_58baba8abaaa4935(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_58BABA8ABAAA4935,
        GROUP_NAME,
        "count_rust_a_w_z_58baba8abaaa4935"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_58baba8abaaa4935)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_58baba8abaaa4935)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_58baba8abaaa4935)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_58baba8abaaa4935)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_58baba8abaaa4935)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_58baba8abaaa4935)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_58baba8abaaa4935)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_58baba8abaaa4935)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_58baba8abaaa4935)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_58baba8abaaa4935)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_58baba8abaaa4935)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_58baba8abaaa4935)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_58baba8abaaa4935)]
    fn reference_58baba8abaaa4935(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_58baba8abaaa4935"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_656669caacc337a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_656669CAACC337A2, GROUP_NAME, "count_rust_s_656669caacc337a2")]
    #[bench::empty(args = (0usize), setup = setup_rust_656669caacc337a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_656669caacc337a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_656669caacc337a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_656669caacc337a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_656669caacc337a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_656669caacc337a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_656669caacc337a2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_656669caacc337a2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_656669caacc337a2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_656669caacc337a2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_656669caacc337a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_656669caacc337a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_656669caacc337a2)]
    fn rust_656669caacc337a2(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_656669caacc337a2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_656669caacc337a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_656669CAACC337A2,
        GROUP_NAME,
        "count_rust_s_656669caacc337a2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_656669caacc337a2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_656669caacc337a2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_656669caacc337a2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_656669caacc337a2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_656669caacc337a2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_656669caacc337a2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_656669caacc337a2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_656669caacc337a2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_656669caacc337a2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_656669caacc337a2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_656669caacc337a2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_656669caacc337a2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_656669caacc337a2)]
    fn reference_656669caacc337a2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_656669caacc337a2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6ed89546243201ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6ED89546243201EA, GROUP_NAME, "count_rust_pl_6ed89546243201ea")]
    #[bench::empty(args = (0usize), setup = setup_rust_6ed89546243201ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6ed89546243201ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6ed89546243201ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6ed89546243201ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6ed89546243201ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6ed89546243201ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6ed89546243201ea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6ed89546243201ea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6ed89546243201ea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6ed89546243201ea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6ed89546243201ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6ed89546243201ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6ed89546243201ea)]
    fn rust_6ed89546243201ea(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6ed89546243201ea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6ed89546243201ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6ED89546243201EA,
        GROUP_NAME,
        "count_rust_pl_6ed89546243201ea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6ed89546243201ea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6ed89546243201ea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6ed89546243201ea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6ed89546243201ea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6ed89546243201ea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6ed89546243201ea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6ed89546243201ea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6ed89546243201ea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6ed89546243201ea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6ed89546243201ea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6ed89546243201ea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6ed89546243201ea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6ed89546243201ea)]
    fn reference_6ed89546243201ea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6ed89546243201ea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7cc232bf65ce39fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7CC232BF65CE39FE, GROUP_NAME, "count_rust_w_s_7cc232bf65ce39fe")]
    #[bench::empty(args = (0usize), setup = setup_rust_7cc232bf65ce39fe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7cc232bf65ce39fe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7cc232bf65ce39fe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7cc232bf65ce39fe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7cc232bf65ce39fe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7cc232bf65ce39fe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7cc232bf65ce39fe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7cc232bf65ce39fe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7cc232bf65ce39fe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7cc232bf65ce39fe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7cc232bf65ce39fe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7cc232bf65ce39fe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7cc232bf65ce39fe)]
    fn rust_7cc232bf65ce39fe(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7cc232bf65ce39fe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7cc232bf65ce39fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7CC232BF65CE39FE,
        GROUP_NAME,
        "count_rust_w_s_7cc232bf65ce39fe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7cc232bf65ce39fe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7cc232bf65ce39fe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7cc232bf65ce39fe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7cc232bf65ce39fe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7cc232bf65ce39fe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7cc232bf65ce39fe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7cc232bf65ce39fe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7cc232bf65ce39fe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7cc232bf65ce39fe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7cc232bf65ce39fe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7cc232bf65ce39fe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7cc232bf65ce39fe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7cc232bf65ce39fe)]
    fn reference_7cc232bf65ce39fe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7cc232bf65ce39fe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7dc8cfbc14a0cdc6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7DC8CFBC14A0CDC6,
        GROUP_NAME,
        "count_rust_a_za_z_d_7dc8cfbc14a0cdc6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7dc8cfbc14a0cdc6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7dc8cfbc14a0cdc6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7dc8cfbc14a0cdc6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7dc8cfbc14a0cdc6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7dc8cfbc14a0cdc6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7dc8cfbc14a0cdc6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7dc8cfbc14a0cdc6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7dc8cfbc14a0cdc6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7dc8cfbc14a0cdc6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7dc8cfbc14a0cdc6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7dc8cfbc14a0cdc6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7dc8cfbc14a0cdc6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7dc8cfbc14a0cdc6)]
    fn rust_7dc8cfbc14a0cdc6(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7dc8cfbc14a0cdc6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7dc8cfbc14a0cdc6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7DC8CFBC14A0CDC6,
        GROUP_NAME,
        "count_rust_a_za_z_d_7dc8cfbc14a0cdc6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7dc8cfbc14a0cdc6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7dc8cfbc14a0cdc6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7dc8cfbc14a0cdc6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7dc8cfbc14a0cdc6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7dc8cfbc14a0cdc6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7dc8cfbc14a0cdc6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7dc8cfbc14a0cdc6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7dc8cfbc14a0cdc6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7dc8cfbc14a0cdc6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7dc8cfbc14a0cdc6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7dc8cfbc14a0cdc6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7dc8cfbc14a0cdc6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7dc8cfbc14a0cdc6)]
    fn reference_7dc8cfbc14a0cdc6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7dc8cfbc14a0cdc6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8a285d3e7e787256(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8A285D3E7E787256, GROUP_NAME, "count_rust_p_l_d_8a285d3e7e787256")]
    #[bench::empty(args = (0usize), setup = setup_rust_8a285d3e7e787256)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8a285d3e7e787256)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8a285d3e7e787256)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8a285d3e7e787256)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8a285d3e7e787256)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8a285d3e7e787256)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8a285d3e7e787256)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8a285d3e7e787256)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8a285d3e7e787256)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8a285d3e7e787256)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8a285d3e7e787256)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8a285d3e7e787256)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8a285d3e7e787256)]
    fn rust_8a285d3e7e787256(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8a285d3e7e787256"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8a285d3e7e787256(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8A285D3E7E787256,
        GROUP_NAME,
        "count_rust_p_l_d_8a285d3e7e787256"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8a285d3e7e787256)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8a285d3e7e787256)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8a285d3e7e787256)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8a285d3e7e787256)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8a285d3e7e787256)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8a285d3e7e787256)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8a285d3e7e787256)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8a285d3e7e787256)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8a285d3e7e787256)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8a285d3e7e787256)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8a285d3e7e787256)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8a285d3e7e787256)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8a285d3e7e787256)]
    fn reference_8a285d3e7e787256(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8a285d3e7e787256"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_973ce8d836679ec0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_973CE8D836679EC0,
        GROUP_NAME,
        "count_rust_pz_pc_ps_973ce8d836679ec0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_973ce8d836679ec0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_973ce8d836679ec0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_973ce8d836679ec0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_973ce8d836679ec0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_973ce8d836679ec0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_973ce8d836679ec0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_973ce8d836679ec0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_973ce8d836679ec0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_973ce8d836679ec0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_973ce8d836679ec0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_973ce8d836679ec0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_973ce8d836679ec0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_973ce8d836679ec0)]
    fn rust_973ce8d836679ec0(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_973ce8d836679ec0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_973ce8d836679ec0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_973CE8D836679EC0,
        GROUP_NAME,
        "count_rust_pz_pc_ps_973ce8d836679ec0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_973ce8d836679ec0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_973ce8d836679ec0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_973ce8d836679ec0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_973ce8d836679ec0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_973ce8d836679ec0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_973ce8d836679ec0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_973ce8d836679ec0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_973ce8d836679ec0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_973ce8d836679ec0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_973ce8d836679ec0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_973ce8d836679ec0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_973ce8d836679ec0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_973ce8d836679ec0)]
    fn reference_973ce8d836679ec0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_973ce8d836679ec0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_97fbd61934061da5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_97FBD61934061DA5,
        GROUP_NAME,
        "count_rust_a_za_z_s_97fbd61934061da5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_97fbd61934061da5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_97fbd61934061da5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_97fbd61934061da5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_97fbd61934061da5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_97fbd61934061da5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_97fbd61934061da5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_97fbd61934061da5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_97fbd61934061da5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_97fbd61934061da5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_97fbd61934061da5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_97fbd61934061da5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_97fbd61934061da5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_97fbd61934061da5)]
    fn rust_97fbd61934061da5(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_97fbd61934061da5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_97fbd61934061da5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_97FBD61934061DA5,
        GROUP_NAME,
        "count_rust_a_za_z_s_97fbd61934061da5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_97fbd61934061da5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_97fbd61934061da5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_97fbd61934061da5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_97fbd61934061da5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_97fbd61934061da5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_97fbd61934061da5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_97fbd61934061da5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_97fbd61934061da5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_97fbd61934061da5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_97fbd61934061da5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_97fbd61934061da5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_97fbd61934061da5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_97fbd61934061da5)]
    fn reference_97fbd61934061da5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_97fbd61934061da5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9eb20867e05a950e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9EB20867E05A950E, GROUP_NAME, "count_rust_a_s_z_9eb20867e05a950e")]
    #[bench::empty(args = (0usize), setup = setup_rust_9eb20867e05a950e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9eb20867e05a950e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9eb20867e05a950e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9eb20867e05a950e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9eb20867e05a950e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9eb20867e05a950e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9eb20867e05a950e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9eb20867e05a950e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9eb20867e05a950e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9eb20867e05a950e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9eb20867e05a950e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9eb20867e05a950e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9eb20867e05a950e)]
    fn rust_9eb20867e05a950e(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9eb20867e05a950e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9eb20867e05a950e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9EB20867E05A950E,
        GROUP_NAME,
        "count_rust_a_s_z_9eb20867e05a950e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9eb20867e05a950e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9eb20867e05a950e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9eb20867e05a950e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9eb20867e05a950e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9eb20867e05a950e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9eb20867e05a950e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9eb20867e05a950e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9eb20867e05a950e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9eb20867e05a950e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9eb20867e05a950e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9eb20867e05a950e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9eb20867e05a950e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9eb20867e05a950e)]
    fn reference_9eb20867e05a950e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9eb20867e05a950e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c83e49c98644b671(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C83E49C98644B671, GROUP_NAME, "count_rust_a_w_z_c83e49c98644b671")]
    #[bench::empty(args = (0usize), setup = setup_rust_c83e49c98644b671)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c83e49c98644b671)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c83e49c98644b671)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c83e49c98644b671)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c83e49c98644b671)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c83e49c98644b671)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c83e49c98644b671)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c83e49c98644b671)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c83e49c98644b671)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c83e49c98644b671)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c83e49c98644b671)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c83e49c98644b671)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c83e49c98644b671)]
    fn rust_c83e49c98644b671(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c83e49c98644b671"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c83e49c98644b671(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C83E49C98644B671,
        GROUP_NAME,
        "count_rust_a_w_z_c83e49c98644b671"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c83e49c98644b671)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c83e49c98644b671)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c83e49c98644b671)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c83e49c98644b671)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c83e49c98644b671)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c83e49c98644b671)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c83e49c98644b671)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c83e49c98644b671)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c83e49c98644b671)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c83e49c98644b671)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c83e49c98644b671)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c83e49c98644b671)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c83e49c98644b671)]
    fn reference_c83e49c98644b671(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c83e49c98644b671"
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
                criterion::BenchmarkId::new(RUST_76E65B444B7DCBFB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_76e65b444b7dcbfb(regime);
                    bencher.iter(|| rust_76e65b444b7dcbfb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_76E65B444B7DCBFB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_76e65b444b7dcbfb(regime);
                    bencher.iter(|| reference_76e65b444b7dcbfb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ECC7C30EDD55E0A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ecc7c30edd55e0a8(regime);
                    bencher.iter(|| rust_ecc7c30edd55e0a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ECC7C30EDD55E0A8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ecc7c30edd55e0a8(regime);
                    bencher.iter(|| reference_ecc7c30edd55e0a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_388765D06CA4753F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_388765d06ca4753f(regime);
                    bencher.iter(|| rust_388765d06ca4753f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_388765D06CA4753F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_388765d06ca4753f(regime);
                    bencher.iter(|| reference_388765d06ca4753f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF295047B84CC207.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf295047b84cc207(regime);
                    bencher.iter(|| rust_cf295047b84cc207(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF295047B84CC207.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf295047b84cc207(regime);
                    bencher.iter(|| reference_cf295047b84cc207(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_707F2BE59D771B24.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_707f2be59d771b24(regime);
                    bencher.iter(|| rust_707f2be59d771b24(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_707F2BE59D771B24.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_707f2be59d771b24(regime);
                    bencher.iter(|| reference_707f2be59d771b24(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_121031ACCC4C0250.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_121031accc4c0250(regime);
                    bencher.iter(|| rust_121031accc4c0250(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_121031ACCC4C0250.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_121031accc4c0250(regime);
                    bencher.iter(|| reference_121031accc4c0250(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0FF0F4133197AABF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0ff0f4133197aabf(regime);
                    bencher.iter(|| rust_0ff0f4133197aabf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0FF0F4133197AABF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0ff0f4133197aabf(regime);
                    bencher.iter(|| reference_0ff0f4133197aabf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B75FFA67ED9A448D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b75ffa67ed9a448d(regime);
                    bencher.iter(|| rust_b75ffa67ed9a448d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B75FFA67ED9A448D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b75ffa67ed9a448d(regime);
                    bencher.iter(|| reference_b75ffa67ed9a448d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3A030D4229E8DE48.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3a030d4229e8de48(regime);
                    bencher.iter(|| rust_3a030d4229e8de48(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3A030D4229E8DE48.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3a030d4229e8de48(regime);
                    bencher.iter(|| reference_3a030d4229e8de48(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A91974A4556A91FD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a91974a4556a91fd(regime);
                    bencher.iter(|| rust_a91974a4556a91fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A91974A4556A91FD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a91974a4556a91fd(regime);
                    bencher.iter(|| reference_a91974a4556a91fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_04DD80669240BF7A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_04dd80669240bf7a(regime);
                    bencher.iter(|| rust_04dd80669240bf7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_04DD80669240BF7A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_04dd80669240bf7a(regime);
                    bencher.iter(|| reference_04dd80669240bf7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C8680AAEA195F6B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c8680aaea195f6b7(regime);
                    bencher.iter(|| rust_c8680aaea195f6b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C8680AAEA195F6B7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c8680aaea195f6b7(regime);
                    bencher.iter(|| reference_c8680aaea195f6b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_90DAB952C918BC75.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_90dab952c918bc75(regime);
                    bencher.iter(|| rust_90dab952c918bc75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_90DAB952C918BC75.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_90dab952c918bc75(regime);
                    bencher.iter(|| reference_90dab952c918bc75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8095F7E8866C7265.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8095f7e8866c7265(regime);
                    bencher.iter(|| rust_8095f7e8866c7265(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8095F7E8866C7265.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8095f7e8866c7265(regime);
                    bencher.iter(|| reference_8095f7e8866c7265(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9F781E77B2EAF7D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9f781e77b2eaf7d1(regime);
                    bencher.iter(|| rust_9f781e77b2eaf7d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9F781E77B2EAF7D1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9f781e77b2eaf7d1(regime);
                    bencher.iter(|| reference_9f781e77b2eaf7d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09602F00A2543056.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09602f00a2543056(regime);
                    bencher.iter(|| rust_09602f00a2543056(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09602F00A2543056.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09602f00a2543056(regime);
                    bencher.iter(|| reference_09602f00a2543056(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3F90BEA28BEEDEDE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3f90bea28beedede(regime);
                    bencher.iter(|| rust_3f90bea28beedede(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3F90BEA28BEEDEDE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3f90bea28beedede(regime);
                    bencher.iter(|| reference_3f90bea28beedede(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_32F21BA8679D90A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_32f21ba8679d90a6(regime);
                    bencher.iter(|| rust_32f21ba8679d90a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_32F21BA8679D90A6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_32f21ba8679d90a6(regime);
                    bencher.iter(|| reference_32f21ba8679d90a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_04C449D2DC96C0A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_04c449d2dc96c0a3(regime);
                    bencher.iter(|| rust_04c449d2dc96c0a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_04C449D2DC96C0A3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_04c449d2dc96c0a3(regime);
                    bencher.iter(|| reference_04c449d2dc96c0a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0AFAA6B487E4552A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0afaa6b487e4552a(regime);
                    bencher.iter(|| rust_0afaa6b487e4552a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0AFAA6B487E4552A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0afaa6b487e4552a(regime);
                    bencher.iter(|| reference_0afaa6b487e4552a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_33A82C203CCD43DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_33a82c203ccd43df(regime);
                    bencher.iter(|| rust_33a82c203ccd43df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_33A82C203CCD43DF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_33a82c203ccd43df(regime);
                    bencher.iter(|| reference_33a82c203ccd43df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_39A9D516124805E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_39a9d516124805e2(regime);
                    bencher.iter(|| rust_39a9d516124805e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_39A9D516124805E2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_39a9d516124805e2(regime);
                    bencher.iter(|| reference_39a9d516124805e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_58BABA8ABAAA4935.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_58baba8abaaa4935(regime);
                    bencher.iter(|| rust_58baba8abaaa4935(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_58BABA8ABAAA4935.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_58baba8abaaa4935(regime);
                    bencher.iter(|| reference_58baba8abaaa4935(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_656669CAACC337A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_656669caacc337a2(regime);
                    bencher.iter(|| rust_656669caacc337a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_656669CAACC337A2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_656669caacc337a2(regime);
                    bencher.iter(|| reference_656669caacc337a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6ED89546243201EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6ed89546243201ea(regime);
                    bencher.iter(|| rust_6ed89546243201ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6ED89546243201EA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6ed89546243201ea(regime);
                    bencher.iter(|| reference_6ed89546243201ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7CC232BF65CE39FE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7cc232bf65ce39fe(regime);
                    bencher.iter(|| rust_7cc232bf65ce39fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7CC232BF65CE39FE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7cc232bf65ce39fe(regime);
                    bencher.iter(|| reference_7cc232bf65ce39fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7DC8CFBC14A0CDC6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7dc8cfbc14a0cdc6(regime);
                    bencher.iter(|| rust_7dc8cfbc14a0cdc6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7DC8CFBC14A0CDC6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7dc8cfbc14a0cdc6(regime);
                    bencher.iter(|| reference_7dc8cfbc14a0cdc6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8A285D3E7E787256.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8a285d3e7e787256(regime);
                    bencher.iter(|| rust_8a285d3e7e787256(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8A285D3E7E787256.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8a285d3e7e787256(regime);
                    bencher.iter(|| reference_8a285d3e7e787256(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_973CE8D836679EC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_973ce8d836679ec0(regime);
                    bencher.iter(|| rust_973ce8d836679ec0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_973CE8D836679EC0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_973ce8d836679ec0(regime);
                    bencher.iter(|| reference_973ce8d836679ec0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_97FBD61934061DA5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_97fbd61934061da5(regime);
                    bencher.iter(|| rust_97fbd61934061da5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_97FBD61934061DA5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_97fbd61934061da5(regime);
                    bencher.iter(|| reference_97fbd61934061da5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9EB20867E05A950E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9eb20867e05a950e(regime);
                    bencher.iter(|| rust_9eb20867e05a950e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9EB20867E05A950E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9eb20867e05a950e(regime);
                    bencher.iter(|| reference_9eb20867e05a950e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C83E49C98644B671.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c83e49c98644b671(regime);
                    bencher.iter(|| rust_c83e49c98644b671(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C83E49C98644B671.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c83e49c98644b671(regime);
                    bencher.iter(|| reference_c83e49c98644b671(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_76E65B444B7DCBFB , REFERENCE_76E65B444B7DCBFB , RUST_ECC7C30EDD55E0A8 , REFERENCE_ECC7C30EDD55E0A8 , RUST_388765D06CA4753F , REFERENCE_388765D06CA4753F , RUST_CF295047B84CC207 , REFERENCE_CF295047B84CC207 , RUST_707F2BE59D771B24 , REFERENCE_707F2BE59D771B24 , RUST_121031ACCC4C0250 , REFERENCE_121031ACCC4C0250 , RUST_0FF0F4133197AABF , REFERENCE_0FF0F4133197AABF , RUST_B75FFA67ED9A448D , REFERENCE_B75FFA67ED9A448D , RUST_3A030D4229E8DE48 , REFERENCE_3A030D4229E8DE48 , RUST_A91974A4556A91FD , REFERENCE_A91974A4556A91FD , RUST_04DD80669240BF7A , REFERENCE_04DD80669240BF7A , RUST_C8680AAEA195F6B7 , REFERENCE_C8680AAEA195F6B7 , RUST_90DAB952C918BC75 , REFERENCE_90DAB952C918BC75 , RUST_8095F7E8866C7265 , REFERENCE_8095F7E8866C7265 , RUST_9F781E77B2EAF7D1 , REFERENCE_9F781E77B2EAF7D1 , RUST_09602F00A2543056 , REFERENCE_09602F00A2543056 , RUST_3F90BEA28BEEDEDE , REFERENCE_3F90BEA28BEEDEDE , RUST_32F21BA8679D90A6 , REFERENCE_32F21BA8679D90A6 , RUST_04C449D2DC96C0A3 , REFERENCE_04C449D2DC96C0A3 , RUST_0AFAA6B487E4552A , REFERENCE_0AFAA6B487E4552A , RUST_33A82C203CCD43DF , REFERENCE_33A82C203CCD43DF , RUST_39A9D516124805E2 , REFERENCE_39A9D516124805E2 , RUST_58BABA8ABAAA4935 , REFERENCE_58BABA8ABAAA4935 , RUST_656669CAACC337A2 , REFERENCE_656669CAACC337A2 , RUST_6ED89546243201EA , REFERENCE_6ED89546243201EA , RUST_7CC232BF65CE39FE , REFERENCE_7CC232BF65CE39FE , RUST_7DC8CFBC14A0CDC6 , REFERENCE_7DC8CFBC14A0CDC6 , RUST_8A285D3E7E787256 , REFERENCE_8A285D3E7E787256 , RUST_973CE8D836679EC0 , REFERENCE_973CE8D836679EC0 , RUST_97FBD61934061DA5 , REFERENCE_97FBD61934061DA5 , RUST_9EB20867E05A950E , REFERENCE_9EB20867E05A950E , RUST_C83E49C98644B671 , REFERENCE_C83E49C98644B671] , } , } ,);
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
