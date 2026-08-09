//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_repeat_ascii_000";
regexity::regex!(Native0, "([[:alpha:]][[:alnum:]_]*\\.?)", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "([[:alpha:]][[:alnum:]_]*\\.?)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "(https:\\/\\/hooks\\.zapier\\.com\\/hooks\\/catch\\/[A-Za-z0-9\\/]{16})",
    dialect = Go
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "(https:\\/\\/hooks\\.zapier\\.com\\/hooks\\/catch\\/[A-Za-z0-9\\/]{16})",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "([A-Z]+)", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "([A-Z]+)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "([a-fA-F0-9]{2})", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "([a-fA-F0-9]{2})", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "(want=0x)([a-z0-9]+)( got=0x)([a-z0-9]+)",
    dialect = Go
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "(want=0x)([a-z0-9]+)( got=0x)([a-z0-9]+)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "(\\[file=)([0-9]+)(\\.ldb\\])", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(\\[file=)([0-9]+)(\\.ldb\\])", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "(_)([a-zA-Z]+)", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(_)([a-zA-Z]+)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "(\\(pos=)([0-9]+)\\)", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(\\(pos=)([0-9]+)\\)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "[a-zA-Z]+('[a-z])?", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "[a-zA-Z]+('[a-z])?", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "[A-Za-z0-9+/]{40,}={0,2}", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "[A-Za-z0-9+/]{40,}={0,2}", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "[A-Z ]+:", dialect = Go);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "[A-Z ]+:", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "[A-Za-z0-9._%+\\-]+@[A-Za-z0-9.\\-]+\\.[A-Za-z]{2,}",
    dialect = Go
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "[A-Za-z0-9._%+\\-]+@[A-Za-z0-9.\\-]+\\.[A-Za-z]{2,}",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\\\+/", dialect = Go);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\\\+/", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "(?m)\\t*result\\.Content = a\\.injectRulesIntoResult\\(tc\\.Name, tc\\.Arguments, result\\.Content\\)",
    dialect = Go
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "(?m)\\t*result\\.Content = a\\.injectRulesIntoResult\\(tc\\.Name, tc\\.Arguments, result\\.Content\\)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "(u)?int([0-9]*)", dialect = Go);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "(u)?int([0-9]*)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "/?usr/share/common-licenses/([0-9A-Za-z_.+-]+[0-9A-Za-z+])",
    dialect = Go
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "/?usr/share/common-licenses/([0-9A-Za-z_.+-]+[0-9A-Za-z+])",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "&?forceLogin=true", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "&?forceLogin=true", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\$([a-zA-Z_][a-zA-Z0-9_]*)", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\$([a-zA-Z_][a-zA-Z0-9_]*)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\.([A-Za-z_][A-Za-z0-9_-]*)", dialect = Go);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\.([A-Za-z_][A-Za-z0-9_-]*)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\$\\{([A-Za-z_][A-Za-z0-9_]*)\\}", dialect = Go);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\$\\{([A-Za-z_][A-Za-z0-9_]*)\\}", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\$\\{([a-zA-Z_][a-zA-Z0-9_]*)\\}", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\$\\{([a-zA-Z_][a-zA-Z0-9_]*)\\}", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "\\.\\./([A-Za-z0-9_][A-Za-z0-9._-]{0,63})/",
    dialect = Go
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "\\.\\./([A-Za-z0-9_][A-Za-z0-9._-]{0,63})/",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "addr=([0-9.]+:[0-9]+)", dialect = Go);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "addr=([0-9.]+:[0-9]+)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "address=([0-9.]+:[0-9]+)", dialect = Go);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "address=([0-9.]+:[0-9]+)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "release/([0-9]+\\.[0-9]+\\.x)(\\+ent)?",
    dialect = Go
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "release/([0-9]+\\.[0-9]+\\.x)(\\+ent)?",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "-([0-9]{1,3}-g[0-9a-f]{5,10}(-dirty)?)",
    dialect = Go
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "-([0-9]{1,3}-g[0-9a-f]{5,10}(-dirty)?)",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "!(`[:/\\.A-Za-z0-9_-]+`)", dialect = Go);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "!(`[:/\\.A-Za-z0-9_-]+`)", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "\\.<(T[a-z]*)>", dialect = Go);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\.<(T[a-z]*)>", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "(?:`)([A-Z_]+)", dialect = Go);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "(?:`)([A-Z_]+)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "commit ([0-9a-f]{32,})", dialect = Go);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "commit ([0-9a-f]{32,})", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "qlen: ([0-9]+)", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "qlen: ([0-9]+)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "total elements: ([0-9]+)", dialect = Go);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "total elements: ([0-9]+)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 15945usize,
        id: "188ec76bd9f656a1",
        pattern: "([[:alpha:]][[:alnum:]_]*\\.?)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Pavanmm1762/Task-management/blob/ccaa032d5c40f7afda8e6726237f2a6c0a16bc93/pkg/mod/golang.org/x/arch@v0.3.0/ppc64/ppc64map/map.go#L739",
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
        index: 16176usize,
        id: "7a31e8ff06537709",
        pattern: "(https:\\/\\/hooks\\.zapier\\.com\\/hooks\\/catch\\/[A-Za-z0-9\\/]{16})",
        engine: "Go regexp (RE2)",
        url: "https://github.com/trufflesecurity/trufflehog/blob/0c952ace0f842f11c75775922d7400335cf60bc6/pkg/detectors/zapierwebhook/zapierwebhook.go#L25",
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
        index: 2364usize,
        id: "db0393a80ad1903b",
        pattern: "([A-Z]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/fs/config/configstruct/configstruct.go",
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
        index: 2537usize,
        id: "efd7b6cc393b5b7e",
        pattern: "([a-fA-F0-9]{2})",
        engine: "Go regexp (RE2)",
        url: "https://github.com/projectdiscovery/nuclei/blob/84b464e6bdc2e9e964d4be19b1a603b2483f79fb/pkg/protocols/common/helpers/responsehighlighter/hexdump.go",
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
        index: 3238usize,
        id: "5bb63a1929792679",
        pattern: "(want=0x)([a-z0-9]+)( got=0x)([a-z0-9]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/cmd/infra/stcrashreceiver/sentry.go",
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
        index: 2690usize,
        id: "c8701e4f23f4ba44",
        pattern: "(\\[file=)([0-9]+)(\\.ldb\\])",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/cmd/infra/stcrashreceiver/sentry.go",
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
        index: 16471usize,
        id: "3b96558d85f6312d",
        pattern: "(_)([a-zA-Z]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/heromicro/omgind/blob/be0b2a38373caf8f02713ca5488a67f8a55fb2d1/pkg/helper/str/conv.go#L79",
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
        index: 2600usize,
        id: "10ae1e7f0949f722",
        pattern: "(\\(pos=)([0-9]+)\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/cmd/infra/stcrashreceiver/sentry.go",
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
        index: 16545usize,
        id: "1efb8dd6478f09f7",
        pattern: "[a-zA-Z]+('[a-z])?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/apache/beam/blob/25cb8b76a96b735ef83cd9ecc7c28aa7c3f9bde1/sdks/go/examples/wordcount/wordcount.go#L146",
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
        index: 16392usize,
        id: "2f2a11675d8aad6c",
        pattern: "[A-Za-z0-9+/]{40,}={0,2}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/esengine/DeepSeek-Reasonix/blob/eac151f2c04bfe4b6dbec86401652c4a74b61731/desktop/crash_app.go#L39",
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
        index: 5573usize,
        id: "8e37ec0342fce6f4",
        pattern: "[A-Z ]+:",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ethereum/go-ethereum/blob/af7c0fd8ee09de71b1034dbe6d1112556b49b59f/internal/flags/helpers.go",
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
        index: 15815usize,
        id: "bb3841244db6c1ce",
        pattern: "[A-Za-z0-9._%+\\-]+@[A-Za-z0-9.\\-]+\\.[A-Za-z]{2,}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mvanhorn/printing-press-library/blob/1af8d703aa36f1da832b5146e0948acfaa7620b9/library/food-and-dining/forkable/internal/learn/recall.go#L1101",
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
        index: 7499usize,
        id: "4838fe3cbf0d7e1f",
        pattern: "\\\\+/",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golangci/golangci-lint/blob/f34e0bb6c3f4a48513018de81894f5bca1e186c1/pkg/fsutils/path_windows.go",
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
        index: 16713usize,
        id: "7dffdf7b82e37f4d",
        pattern: "(?m)\\t*result\\.Content = a\\.injectRulesIntoResult\\(tc\\.Name, tc\\.Arguments, result\\.Content\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/topcheer/ggcode/blob/587795b485544fcb5649c8d936b4d6ca81c7c98d/internal/agent/zz_issue1165_test.go#L43",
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
        index: 3224usize,
        id: "6a3433a46baec0b2",
        pattern: "(u)?int([0-9]*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ethereum/go-ethereum/blob/af7c0fd8ee09de71b1034dbe6d1112556b49b59f/accounts/abi/abigen/bind.go",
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
        index: 3592usize,
        id: "833c93aae91e4d85",
        pattern: "/?usr/share/common-licenses/([0-9A-Za-z_.+-]+[0-9A-Za-z+])",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/fanal/analyzer/pkg/dpkg/copyright.go",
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
        index: 15744usize,
        id: "993c248579e58301",
        pattern: "&?forceLogin=true",
        engine: "Go regexp (RE2)",
        url: "https://github.com/grafana/grafana/blob/5e3a02f81d2aadf4bf24fe49ed97d872556f5bf9/pkg/middleware/auth.go#L122",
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
        index: 16669usize,
        id: "cdd3a6deecd188bc",
        pattern: "\\$([a-zA-Z_][a-zA-Z0-9_]*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/zigai/kwinl/blob/2020d34dd7acd9443539d9a070613419b2af9d39/main.go#L6935",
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
        index: 16081usize,
        id: "e1f14df2d8201b87",
        pattern: "\\.([A-Za-z_][A-Za-z0-9_-]*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/zenryokukikai/omoikane/blob/2e16a007977cb5358379f9fd9379fa6f3d8e342c/internal/dashboard/class_css_guard_test.go#L109",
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
        index: 16134usize,
        id: "a4437961b2770ace",
        pattern: "\\$\\{([A-Za-z_][A-Za-z0-9_]*)\\}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/lunogram/platform/blob/617924bc29043a35c6f858c8c7ba0a50ef1046ca/internal/webhook/config.go#L114",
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
        index: 16668usize,
        id: "bb1c6993f5366b4e",
        pattern: "\\$\\{([a-zA-Z_][a-zA-Z0-9_]*)\\}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/zigai/kwinl/blob/2020d34dd7acd9443539d9a070613419b2af9d39/main.go#L6934",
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
        index: 16210usize,
        id: "1f6c192b6edc5b86",
        pattern: "\\.\\./([A-Za-z0-9_][A-Za-z0-9._-]{0,63})/",
        engine: "Go regexp (RE2)",
        url: "https://github.com/girginos/gpanel/blob/35fc06ca610d09c80d22d0426c6a1f2a91fda5ba/internal/tasima/aktar.go#L1557",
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
        index: 16598usize,
        id: "9a24b9156ba2ab52",
        pattern: "addr=([0-9.]+:[0-9]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/coder/coder/blob/8bf271c5030fdc0cd06ab1d3c0f5714712a1c8d5/enterprise/cli/aigatewaystart_test.go#L725",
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
        index: 16597usize,
        id: "c0537d0caae985c5",
        pattern: "address=([0-9.]+:[0-9]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/coder/coder/blob/8bf271c5030fdc0cd06ab1d3c0f5714712a1c8d5/enterprise/cli/aigatewaystart_test.go#L205",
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
        index: 13699usize,
        id: "3940b023dbc42a04",
        pattern: "release/([0-9]+\\.[0-9]+\\.x)(\\+ent)?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/tools/pipeline/internal/pkg/github/collect_artifact_shas.go",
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
        index: 3297usize,
        id: "bc1e622810808066",
        pattern: "-([0-9]{1,3}-g[0-9a-f]{5,10}(-dirty)?)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/build.go",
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
        index: 251usize,
        id: "66b5301a7f190141",
        pattern: "!(`[:/\\.A-Za-z0-9_-]+`)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ethereum/go-ethereum/blob/af7c0fd8ee09de71b1034dbe6d1112556b49b59f/internal/debug/api.go",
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
        index: 15739usize,
        id: "c5007bde6f6f1706",
        pattern: "\\.<(T[a-z]*)>",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golang/go/blob/603439a1c6f2d37c7f02e246342847056ed04c21/src/simd/archsimd/_gen/simdgen/arm64/instruction.go#L22",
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
        index: 16447usize,
        id: "033261a7d093f608",
        pattern: "(?:`)([A-Z_]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aiven/aiven-operator/blob/7aaa656c3f34dd2c7caa627a0ead1882cfcaaa5d/generators/docs/generator.go#L436",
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
        index: 13156usize,
        id: "598e0ab24fa9e11c",
        pattern: "commit ([0-9a-f]{32,})",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/bin/check-merged.go",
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
        index: 13677usize,
        id: "8c778e1374dd3fd9",
        pattern: "qlen: ([0-9]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/moby/moby/blob/dbce273b35867b1559301d5b72dc1d557264ec1b/daemon/libnetwork/cmd/networkdb-test/dbclient/ndbClient.go",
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
        index: 13819usize,
        id: "9b6a99e848679720",
        pattern: "total elements: ([0-9]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/moby/moby/blob/dbce273b35867b1559301d5b72dc1d557264ec1b/daemon/libnetwork/cmd/networkdb-test/dbclient/ndbClient.go",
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
    fn setup_rust_188ec76bd9f656a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_188EC76BD9F656A1,
        GROUP_NAME,
        "count_rust_alpha_alnum_188ec76bd9f656a1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_188ec76bd9f656a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_188ec76bd9f656a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_188ec76bd9f656a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_188ec76bd9f656a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_188ec76bd9f656a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_188ec76bd9f656a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_188ec76bd9f656a1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_188ec76bd9f656a1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_188ec76bd9f656a1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_188ec76bd9f656a1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_188ec76bd9f656a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_188ec76bd9f656a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_188ec76bd9f656a1)]
    fn rust_188ec76bd9f656a1(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_188ec76bd9f656a1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_188ec76bd9f656a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_188EC76BD9F656A1,
        GROUP_NAME,
        "count_rust_alpha_alnum_188ec76bd9f656a1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_188ec76bd9f656a1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_188ec76bd9f656a1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_188ec76bd9f656a1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_188ec76bd9f656a1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_188ec76bd9f656a1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_188ec76bd9f656a1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_188ec76bd9f656a1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_188ec76bd9f656a1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_188ec76bd9f656a1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_188ec76bd9f656a1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_188ec76bd9f656a1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_188ec76bd9f656a1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_188ec76bd9f656a1)]
    fn reference_188ec76bd9f656a1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_188ec76bd9f656a1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7a31e8ff06537709(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7A31E8FF06537709,
        GROUP_NAME,
        "count_rust_https_hooks_zapier_com_7a31e8ff06537709"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7a31e8ff06537709)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7a31e8ff06537709)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7a31e8ff06537709)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7a31e8ff06537709)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7a31e8ff06537709)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7a31e8ff06537709)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7a31e8ff06537709)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7a31e8ff06537709)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7a31e8ff06537709)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7a31e8ff06537709)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7a31e8ff06537709)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7a31e8ff06537709)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7a31e8ff06537709)]
    fn rust_7a31e8ff06537709(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7a31e8ff06537709"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a31e8ff06537709(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A31E8FF06537709,
        GROUP_NAME,
        "count_rust_https_hooks_zapier_com_7a31e8ff06537709"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a31e8ff06537709)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a31e8ff06537709)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a31e8ff06537709)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a31e8ff06537709)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a31e8ff06537709)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a31e8ff06537709)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a31e8ff06537709)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a31e8ff06537709)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a31e8ff06537709)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a31e8ff06537709)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a31e8ff06537709)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a31e8ff06537709)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a31e8ff06537709)]
    fn reference_7a31e8ff06537709(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a31e8ff06537709"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_db0393a80ad1903b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DB0393A80AD1903B, GROUP_NAME, "count_rust_a_z_db0393a80ad1903b")]
    #[bench::empty(args = (0usize), setup = setup_rust_db0393a80ad1903b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_db0393a80ad1903b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_db0393a80ad1903b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_db0393a80ad1903b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_db0393a80ad1903b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_db0393a80ad1903b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_db0393a80ad1903b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_db0393a80ad1903b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_db0393a80ad1903b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_db0393a80ad1903b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_db0393a80ad1903b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_db0393a80ad1903b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_db0393a80ad1903b)]
    fn rust_db0393a80ad1903b(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_db0393a80ad1903b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_db0393a80ad1903b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DB0393A80AD1903B,
        GROUP_NAME,
        "count_rust_a_z_db0393a80ad1903b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_db0393a80ad1903b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_db0393a80ad1903b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_db0393a80ad1903b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_db0393a80ad1903b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_db0393a80ad1903b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_db0393a80ad1903b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_db0393a80ad1903b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_db0393a80ad1903b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_db0393a80ad1903b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_db0393a80ad1903b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_db0393a80ad1903b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_db0393a80ad1903b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_db0393a80ad1903b)]
    fn reference_db0393a80ad1903b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_db0393a80ad1903b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_efd7b6cc393b5b7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EFD7B6CC393B5B7E,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_efd7b6cc393b5b7e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_efd7b6cc393b5b7e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_efd7b6cc393b5b7e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_efd7b6cc393b5b7e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_efd7b6cc393b5b7e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_efd7b6cc393b5b7e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_efd7b6cc393b5b7e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_efd7b6cc393b5b7e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_efd7b6cc393b5b7e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_efd7b6cc393b5b7e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_efd7b6cc393b5b7e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_efd7b6cc393b5b7e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_efd7b6cc393b5b7e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_efd7b6cc393b5b7e)]
    fn rust_efd7b6cc393b5b7e(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_efd7b6cc393b5b7e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_efd7b6cc393b5b7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EFD7B6CC393B5B7E,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_efd7b6cc393b5b7e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_efd7b6cc393b5b7e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_efd7b6cc393b5b7e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_efd7b6cc393b5b7e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_efd7b6cc393b5b7e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_efd7b6cc393b5b7e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_efd7b6cc393b5b7e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_efd7b6cc393b5b7e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_efd7b6cc393b5b7e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_efd7b6cc393b5b7e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_efd7b6cc393b5b7e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_efd7b6cc393b5b7e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_efd7b6cc393b5b7e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_efd7b6cc393b5b7e)]
    fn reference_efd7b6cc393b5b7e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_efd7b6cc393b5b7e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5bb63a1929792679(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5BB63A1929792679,
        GROUP_NAME,
        "count_rust_want_0x_a_z0_5bb63a1929792679"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5bb63a1929792679)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5bb63a1929792679)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5bb63a1929792679)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5bb63a1929792679)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5bb63a1929792679)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5bb63a1929792679)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5bb63a1929792679)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5bb63a1929792679)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5bb63a1929792679)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5bb63a1929792679)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5bb63a1929792679)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5bb63a1929792679)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5bb63a1929792679)]
    fn rust_5bb63a1929792679(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5bb63a1929792679"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5bb63a1929792679(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5BB63A1929792679,
        GROUP_NAME,
        "count_rust_want_0x_a_z0_5bb63a1929792679"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5bb63a1929792679)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5bb63a1929792679)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5bb63a1929792679)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5bb63a1929792679)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5bb63a1929792679)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5bb63a1929792679)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5bb63a1929792679)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5bb63a1929792679)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5bb63a1929792679)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5bb63a1929792679)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5bb63a1929792679)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5bb63a1929792679)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5bb63a1929792679)]
    fn reference_5bb63a1929792679(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5bb63a1929792679"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c8701e4f23f4ba44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C8701E4F23F4BA44,
        GROUP_NAME,
        "count_rust_file_0_9_ldb_c8701e4f23f4ba44"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c8701e4f23f4ba44)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c8701e4f23f4ba44)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c8701e4f23f4ba44)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c8701e4f23f4ba44)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c8701e4f23f4ba44)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c8701e4f23f4ba44)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c8701e4f23f4ba44)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c8701e4f23f4ba44)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c8701e4f23f4ba44)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c8701e4f23f4ba44)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c8701e4f23f4ba44)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c8701e4f23f4ba44)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c8701e4f23f4ba44)]
    fn rust_c8701e4f23f4ba44(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c8701e4f23f4ba44"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c8701e4f23f4ba44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C8701E4F23F4BA44,
        GROUP_NAME,
        "count_rust_file_0_9_ldb_c8701e4f23f4ba44"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c8701e4f23f4ba44)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c8701e4f23f4ba44)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c8701e4f23f4ba44)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c8701e4f23f4ba44)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c8701e4f23f4ba44)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c8701e4f23f4ba44)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c8701e4f23f4ba44)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c8701e4f23f4ba44)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c8701e4f23f4ba44)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c8701e4f23f4ba44)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c8701e4f23f4ba44)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c8701e4f23f4ba44)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c8701e4f23f4ba44)]
    fn reference_c8701e4f23f4ba44(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c8701e4f23f4ba44"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3b96558d85f6312d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3B96558D85F6312D,
        GROUP_NAME,
        "count_rust_a_za_z_3b96558d85f6312d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3b96558d85f6312d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3b96558d85f6312d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3b96558d85f6312d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3b96558d85f6312d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3b96558d85f6312d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3b96558d85f6312d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3b96558d85f6312d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3b96558d85f6312d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3b96558d85f6312d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3b96558d85f6312d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3b96558d85f6312d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3b96558d85f6312d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3b96558d85f6312d)]
    fn rust_3b96558d85f6312d(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3b96558d85f6312d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3b96558d85f6312d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3B96558D85F6312D,
        GROUP_NAME,
        "count_rust_a_za_z_3b96558d85f6312d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3b96558d85f6312d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3b96558d85f6312d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3b96558d85f6312d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3b96558d85f6312d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3b96558d85f6312d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3b96558d85f6312d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3b96558d85f6312d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3b96558d85f6312d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3b96558d85f6312d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3b96558d85f6312d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3b96558d85f6312d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3b96558d85f6312d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3b96558d85f6312d)]
    fn reference_3b96558d85f6312d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3b96558d85f6312d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_10ae1e7f0949f722(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_10AE1E7F0949F722,
        GROUP_NAME,
        "count_rust_pos_0_9_10ae1e7f0949f722"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_10ae1e7f0949f722)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_10ae1e7f0949f722)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_10ae1e7f0949f722)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_10ae1e7f0949f722)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_10ae1e7f0949f722)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_10ae1e7f0949f722)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_10ae1e7f0949f722)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_10ae1e7f0949f722)]
    #[bench::space_run(args = (8usize), setup = setup_rust_10ae1e7f0949f722)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_10ae1e7f0949f722)]
    #[bench::alternating(args = (10usize), setup = setup_rust_10ae1e7f0949f722)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_10ae1e7f0949f722)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_10ae1e7f0949f722)]
    fn rust_10ae1e7f0949f722(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_10ae1e7f0949f722"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_10ae1e7f0949f722(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_10AE1E7F0949F722,
        GROUP_NAME,
        "count_rust_pos_0_9_10ae1e7f0949f722"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_10ae1e7f0949f722)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_10ae1e7f0949f722)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_10ae1e7f0949f722)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_10ae1e7f0949f722)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_10ae1e7f0949f722)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_10ae1e7f0949f722)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_10ae1e7f0949f722)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_10ae1e7f0949f722)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_10ae1e7f0949f722)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_10ae1e7f0949f722)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_10ae1e7f0949f722)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_10ae1e7f0949f722)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_10ae1e7f0949f722)]
    fn reference_10ae1e7f0949f722(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_10ae1e7f0949f722"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1efb8dd6478f09f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1EFB8DD6478F09F7,
        GROUP_NAME,
        "count_rust_a_za_z_a_1efb8dd6478f09f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1efb8dd6478f09f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1efb8dd6478f09f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1efb8dd6478f09f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1efb8dd6478f09f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1efb8dd6478f09f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1efb8dd6478f09f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1efb8dd6478f09f7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1efb8dd6478f09f7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1efb8dd6478f09f7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1efb8dd6478f09f7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1efb8dd6478f09f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1efb8dd6478f09f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1efb8dd6478f09f7)]
    fn rust_1efb8dd6478f09f7(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1efb8dd6478f09f7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1efb8dd6478f09f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1EFB8DD6478F09F7,
        GROUP_NAME,
        "count_rust_a_za_z_a_1efb8dd6478f09f7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1efb8dd6478f09f7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1efb8dd6478f09f7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1efb8dd6478f09f7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1efb8dd6478f09f7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1efb8dd6478f09f7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1efb8dd6478f09f7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1efb8dd6478f09f7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1efb8dd6478f09f7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1efb8dd6478f09f7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1efb8dd6478f09f7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1efb8dd6478f09f7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1efb8dd6478f09f7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1efb8dd6478f09f7)]
    fn reference_1efb8dd6478f09f7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1efb8dd6478f09f7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2f2a11675d8aad6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2F2A11675D8AAD6C,
        GROUP_NAME,
        "count_rust_a_za_z0_9_2f2a11675d8aad6c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2f2a11675d8aad6c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2f2a11675d8aad6c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2f2a11675d8aad6c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2f2a11675d8aad6c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2f2a11675d8aad6c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2f2a11675d8aad6c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2f2a11675d8aad6c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2f2a11675d8aad6c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2f2a11675d8aad6c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2f2a11675d8aad6c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2f2a11675d8aad6c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2f2a11675d8aad6c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2f2a11675d8aad6c)]
    fn rust_2f2a11675d8aad6c(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2f2a11675d8aad6c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f2a11675d8aad6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F2A11675D8AAD6C,
        GROUP_NAME,
        "count_rust_a_za_z0_9_2f2a11675d8aad6c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f2a11675d8aad6c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f2a11675d8aad6c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f2a11675d8aad6c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f2a11675d8aad6c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f2a11675d8aad6c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f2a11675d8aad6c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f2a11675d8aad6c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f2a11675d8aad6c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f2a11675d8aad6c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f2a11675d8aad6c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f2a11675d8aad6c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f2a11675d8aad6c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f2a11675d8aad6c)]
    fn reference_2f2a11675d8aad6c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f2a11675d8aad6c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8e37ec0342fce6f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8E37EC0342FCE6F4, GROUP_NAME, "count_rust_a_z_8e37ec0342fce6f4")]
    #[bench::empty(args = (0usize), setup = setup_rust_8e37ec0342fce6f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8e37ec0342fce6f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8e37ec0342fce6f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8e37ec0342fce6f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8e37ec0342fce6f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8e37ec0342fce6f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8e37ec0342fce6f4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8e37ec0342fce6f4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8e37ec0342fce6f4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8e37ec0342fce6f4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8e37ec0342fce6f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8e37ec0342fce6f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8e37ec0342fce6f4)]
    fn rust_8e37ec0342fce6f4(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8e37ec0342fce6f4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8e37ec0342fce6f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8E37EC0342FCE6F4,
        GROUP_NAME,
        "count_rust_a_z_8e37ec0342fce6f4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8e37ec0342fce6f4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8e37ec0342fce6f4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8e37ec0342fce6f4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8e37ec0342fce6f4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8e37ec0342fce6f4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8e37ec0342fce6f4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8e37ec0342fce6f4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8e37ec0342fce6f4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8e37ec0342fce6f4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8e37ec0342fce6f4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8e37ec0342fce6f4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8e37ec0342fce6f4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8e37ec0342fce6f4)]
    fn reference_8e37ec0342fce6f4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8e37ec0342fce6f4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bb3841244db6c1ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BB3841244DB6C1CE,
        GROUP_NAME,
        "count_rust_a_za_z0_9_bb3841244db6c1ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bb3841244db6c1ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bb3841244db6c1ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bb3841244db6c1ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bb3841244db6c1ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bb3841244db6c1ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bb3841244db6c1ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bb3841244db6c1ce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bb3841244db6c1ce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bb3841244db6c1ce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bb3841244db6c1ce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bb3841244db6c1ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bb3841244db6c1ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bb3841244db6c1ce)]
    fn rust_bb3841244db6c1ce(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bb3841244db6c1ce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bb3841244db6c1ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BB3841244DB6C1CE,
        GROUP_NAME,
        "count_rust_a_za_z0_9_bb3841244db6c1ce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bb3841244db6c1ce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bb3841244db6c1ce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bb3841244db6c1ce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bb3841244db6c1ce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bb3841244db6c1ce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bb3841244db6c1ce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bb3841244db6c1ce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bb3841244db6c1ce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bb3841244db6c1ce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bb3841244db6c1ce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bb3841244db6c1ce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bb3841244db6c1ce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bb3841244db6c1ce)]
    fn reference_bb3841244db6c1ce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bb3841244db6c1ce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4838fe3cbf0d7e1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4838FE3CBF0D7E1F,
        GROUP_NAME,
        "count_rust_pattern_4838fe3cbf0d7e1f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4838fe3cbf0d7e1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4838fe3cbf0d7e1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4838fe3cbf0d7e1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4838fe3cbf0d7e1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4838fe3cbf0d7e1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4838fe3cbf0d7e1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4838fe3cbf0d7e1f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4838fe3cbf0d7e1f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4838fe3cbf0d7e1f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4838fe3cbf0d7e1f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4838fe3cbf0d7e1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4838fe3cbf0d7e1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4838fe3cbf0d7e1f)]
    fn rust_4838fe3cbf0d7e1f(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4838fe3cbf0d7e1f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4838fe3cbf0d7e1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4838FE3CBF0D7E1F,
        GROUP_NAME,
        "count_rust_pattern_4838fe3cbf0d7e1f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4838fe3cbf0d7e1f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4838fe3cbf0d7e1f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4838fe3cbf0d7e1f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4838fe3cbf0d7e1f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4838fe3cbf0d7e1f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4838fe3cbf0d7e1f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4838fe3cbf0d7e1f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4838fe3cbf0d7e1f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4838fe3cbf0d7e1f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4838fe3cbf0d7e1f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4838fe3cbf0d7e1f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4838fe3cbf0d7e1f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4838fe3cbf0d7e1f)]
    fn reference_4838fe3cbf0d7e1f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4838fe3cbf0d7e1f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7dffdf7b82e37f4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7DFFDF7B82E37F4D,
        GROUP_NAME,
        "count_rust_m_t_result_content_7dffdf7b82e37f4d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7dffdf7b82e37f4d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7dffdf7b82e37f4d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7dffdf7b82e37f4d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7dffdf7b82e37f4d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7dffdf7b82e37f4d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7dffdf7b82e37f4d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7dffdf7b82e37f4d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7dffdf7b82e37f4d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7dffdf7b82e37f4d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7dffdf7b82e37f4d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7dffdf7b82e37f4d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7dffdf7b82e37f4d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7dffdf7b82e37f4d)]
    fn rust_7dffdf7b82e37f4d(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7dffdf7b82e37f4d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7dffdf7b82e37f4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7DFFDF7B82E37F4D,
        GROUP_NAME,
        "count_rust_m_t_result_content_7dffdf7b82e37f4d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7dffdf7b82e37f4d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7dffdf7b82e37f4d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7dffdf7b82e37f4d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7dffdf7b82e37f4d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7dffdf7b82e37f4d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7dffdf7b82e37f4d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7dffdf7b82e37f4d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7dffdf7b82e37f4d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7dffdf7b82e37f4d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7dffdf7b82e37f4d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7dffdf7b82e37f4d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7dffdf7b82e37f4d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7dffdf7b82e37f4d)]
    fn reference_7dffdf7b82e37f4d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7dffdf7b82e37f4d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6a3433a46baec0b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6A3433A46BAEC0B2,
        GROUP_NAME,
        "count_rust_u_int_0_9_6a3433a46baec0b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6a3433a46baec0b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6a3433a46baec0b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6a3433a46baec0b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6a3433a46baec0b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6a3433a46baec0b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6a3433a46baec0b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6a3433a46baec0b2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6a3433a46baec0b2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6a3433a46baec0b2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6a3433a46baec0b2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6a3433a46baec0b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6a3433a46baec0b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6a3433a46baec0b2)]
    fn rust_6a3433a46baec0b2(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6a3433a46baec0b2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a3433a46baec0b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A3433A46BAEC0B2,
        GROUP_NAME,
        "count_rust_u_int_0_9_6a3433a46baec0b2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a3433a46baec0b2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a3433a46baec0b2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a3433a46baec0b2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a3433a46baec0b2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a3433a46baec0b2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a3433a46baec0b2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a3433a46baec0b2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a3433a46baec0b2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a3433a46baec0b2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a3433a46baec0b2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a3433a46baec0b2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a3433a46baec0b2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a3433a46baec0b2)]
    fn reference_6a3433a46baec0b2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a3433a46baec0b2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_833c93aae91e4d85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_833C93AAE91E4D85,
        GROUP_NAME,
        "count_rust_usr_share_common_licenses_833c93aae91e4d85"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_833c93aae91e4d85)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_833c93aae91e4d85)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_833c93aae91e4d85)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_833c93aae91e4d85)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_833c93aae91e4d85)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_833c93aae91e4d85)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_833c93aae91e4d85)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_833c93aae91e4d85)]
    #[bench::space_run(args = (8usize), setup = setup_rust_833c93aae91e4d85)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_833c93aae91e4d85)]
    #[bench::alternating(args = (10usize), setup = setup_rust_833c93aae91e4d85)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_833c93aae91e4d85)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_833c93aae91e4d85)]
    fn rust_833c93aae91e4d85(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_833c93aae91e4d85"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_833c93aae91e4d85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_833C93AAE91E4D85,
        GROUP_NAME,
        "count_rust_usr_share_common_licenses_833c93aae91e4d85"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_833c93aae91e4d85)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_833c93aae91e4d85)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_833c93aae91e4d85)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_833c93aae91e4d85)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_833c93aae91e4d85)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_833c93aae91e4d85)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_833c93aae91e4d85)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_833c93aae91e4d85)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_833c93aae91e4d85)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_833c93aae91e4d85)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_833c93aae91e4d85)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_833c93aae91e4d85)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_833c93aae91e4d85)]
    fn reference_833c93aae91e4d85(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_833c93aae91e4d85"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_993c248579e58301(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_993C248579E58301,
        GROUP_NAME,
        "count_rust_forcelogin_true_993c248579e58301"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_993c248579e58301)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_993c248579e58301)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_993c248579e58301)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_993c248579e58301)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_993c248579e58301)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_993c248579e58301)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_993c248579e58301)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_993c248579e58301)]
    #[bench::space_run(args = (8usize), setup = setup_rust_993c248579e58301)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_993c248579e58301)]
    #[bench::alternating(args = (10usize), setup = setup_rust_993c248579e58301)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_993c248579e58301)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_993c248579e58301)]
    fn rust_993c248579e58301(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_993c248579e58301"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_993c248579e58301(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_993C248579E58301,
        GROUP_NAME,
        "count_rust_forcelogin_true_993c248579e58301"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_993c248579e58301)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_993c248579e58301)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_993c248579e58301)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_993c248579e58301)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_993c248579e58301)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_993c248579e58301)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_993c248579e58301)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_993c248579e58301)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_993c248579e58301)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_993c248579e58301)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_993c248579e58301)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_993c248579e58301)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_993c248579e58301)]
    fn reference_993c248579e58301(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_993c248579e58301"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cdd3a6deecd188bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CDD3A6DEECD188BC,
        GROUP_NAME,
        "count_rust_a_za_z_a_cdd3a6deecd188bc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cdd3a6deecd188bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cdd3a6deecd188bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cdd3a6deecd188bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cdd3a6deecd188bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cdd3a6deecd188bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cdd3a6deecd188bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cdd3a6deecd188bc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cdd3a6deecd188bc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cdd3a6deecd188bc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cdd3a6deecd188bc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cdd3a6deecd188bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cdd3a6deecd188bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cdd3a6deecd188bc)]
    fn rust_cdd3a6deecd188bc(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cdd3a6deecd188bc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cdd3a6deecd188bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CDD3A6DEECD188BC,
        GROUP_NAME,
        "count_rust_a_za_z_a_cdd3a6deecd188bc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cdd3a6deecd188bc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cdd3a6deecd188bc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cdd3a6deecd188bc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cdd3a6deecd188bc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cdd3a6deecd188bc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cdd3a6deecd188bc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cdd3a6deecd188bc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cdd3a6deecd188bc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cdd3a6deecd188bc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cdd3a6deecd188bc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cdd3a6deecd188bc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cdd3a6deecd188bc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cdd3a6deecd188bc)]
    fn reference_cdd3a6deecd188bc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cdd3a6deecd188bc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e1f14df2d8201b87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E1F14DF2D8201B87,
        GROUP_NAME,
        "count_rust_a_za_z_a_e1f14df2d8201b87"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e1f14df2d8201b87)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e1f14df2d8201b87)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e1f14df2d8201b87)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e1f14df2d8201b87)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e1f14df2d8201b87)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e1f14df2d8201b87)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e1f14df2d8201b87)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e1f14df2d8201b87)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e1f14df2d8201b87)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e1f14df2d8201b87)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e1f14df2d8201b87)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e1f14df2d8201b87)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e1f14df2d8201b87)]
    fn rust_e1f14df2d8201b87(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e1f14df2d8201b87"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e1f14df2d8201b87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E1F14DF2D8201B87,
        GROUP_NAME,
        "count_rust_a_za_z_a_e1f14df2d8201b87"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e1f14df2d8201b87)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e1f14df2d8201b87)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e1f14df2d8201b87)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e1f14df2d8201b87)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e1f14df2d8201b87)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e1f14df2d8201b87)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e1f14df2d8201b87)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e1f14df2d8201b87)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e1f14df2d8201b87)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e1f14df2d8201b87)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e1f14df2d8201b87)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e1f14df2d8201b87)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e1f14df2d8201b87)]
    fn reference_e1f14df2d8201b87(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e1f14df2d8201b87"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a4437961b2770ace(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A4437961B2770ACE,
        GROUP_NAME,
        "count_rust_a_za_z_a_a4437961b2770ace"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a4437961b2770ace)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a4437961b2770ace)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a4437961b2770ace)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a4437961b2770ace)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a4437961b2770ace)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a4437961b2770ace)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a4437961b2770ace)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a4437961b2770ace)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a4437961b2770ace)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a4437961b2770ace)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a4437961b2770ace)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a4437961b2770ace)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a4437961b2770ace)]
    fn rust_a4437961b2770ace(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a4437961b2770ace"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a4437961b2770ace(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A4437961B2770ACE,
        GROUP_NAME,
        "count_rust_a_za_z_a_a4437961b2770ace"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a4437961b2770ace)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a4437961b2770ace)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a4437961b2770ace)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a4437961b2770ace)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a4437961b2770ace)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a4437961b2770ace)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a4437961b2770ace)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a4437961b2770ace)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a4437961b2770ace)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a4437961b2770ace)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a4437961b2770ace)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a4437961b2770ace)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a4437961b2770ace)]
    fn reference_a4437961b2770ace(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a4437961b2770ace"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bb1c6993f5366b4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BB1C6993F5366B4E,
        GROUP_NAME,
        "count_rust_a_za_z_a_bb1c6993f5366b4e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bb1c6993f5366b4e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bb1c6993f5366b4e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bb1c6993f5366b4e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bb1c6993f5366b4e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bb1c6993f5366b4e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bb1c6993f5366b4e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bb1c6993f5366b4e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bb1c6993f5366b4e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bb1c6993f5366b4e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bb1c6993f5366b4e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bb1c6993f5366b4e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bb1c6993f5366b4e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bb1c6993f5366b4e)]
    fn rust_bb1c6993f5366b4e(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bb1c6993f5366b4e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bb1c6993f5366b4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BB1C6993F5366B4E,
        GROUP_NAME,
        "count_rust_a_za_z_a_bb1c6993f5366b4e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bb1c6993f5366b4e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bb1c6993f5366b4e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bb1c6993f5366b4e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bb1c6993f5366b4e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bb1c6993f5366b4e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bb1c6993f5366b4e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bb1c6993f5366b4e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bb1c6993f5366b4e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bb1c6993f5366b4e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bb1c6993f5366b4e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bb1c6993f5366b4e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bb1c6993f5366b4e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bb1c6993f5366b4e)]
    fn reference_bb1c6993f5366b4e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bb1c6993f5366b4e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1f6c192b6edc5b86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1F6C192B6EDC5B86,
        GROUP_NAME,
        "count_rust_a_za_z0_9_1f6c192b6edc5b86"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1f6c192b6edc5b86)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1f6c192b6edc5b86)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1f6c192b6edc5b86)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1f6c192b6edc5b86)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1f6c192b6edc5b86)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1f6c192b6edc5b86)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1f6c192b6edc5b86)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1f6c192b6edc5b86)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1f6c192b6edc5b86)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1f6c192b6edc5b86)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1f6c192b6edc5b86)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1f6c192b6edc5b86)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1f6c192b6edc5b86)]
    fn rust_1f6c192b6edc5b86(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1f6c192b6edc5b86"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1f6c192b6edc5b86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1F6C192B6EDC5B86,
        GROUP_NAME,
        "count_rust_a_za_z0_9_1f6c192b6edc5b86"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1f6c192b6edc5b86)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1f6c192b6edc5b86)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1f6c192b6edc5b86)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1f6c192b6edc5b86)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1f6c192b6edc5b86)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1f6c192b6edc5b86)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1f6c192b6edc5b86)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1f6c192b6edc5b86)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1f6c192b6edc5b86)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1f6c192b6edc5b86)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1f6c192b6edc5b86)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1f6c192b6edc5b86)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1f6c192b6edc5b86)]
    fn reference_1f6c192b6edc5b86(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1f6c192b6edc5b86"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9a24b9156ba2ab52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9A24B9156BA2AB52,
        GROUP_NAME,
        "count_rust_addr_0_9_0_9a24b9156ba2ab52"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9a24b9156ba2ab52)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9a24b9156ba2ab52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9a24b9156ba2ab52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9a24b9156ba2ab52)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9a24b9156ba2ab52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9a24b9156ba2ab52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9a24b9156ba2ab52)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9a24b9156ba2ab52)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9a24b9156ba2ab52)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9a24b9156ba2ab52)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9a24b9156ba2ab52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9a24b9156ba2ab52)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9a24b9156ba2ab52)]
    fn rust_9a24b9156ba2ab52(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9a24b9156ba2ab52"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9a24b9156ba2ab52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9A24B9156BA2AB52,
        GROUP_NAME,
        "count_rust_addr_0_9_0_9a24b9156ba2ab52"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9a24b9156ba2ab52)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9a24b9156ba2ab52)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9a24b9156ba2ab52)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9a24b9156ba2ab52)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9a24b9156ba2ab52)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9a24b9156ba2ab52)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9a24b9156ba2ab52)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9a24b9156ba2ab52)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9a24b9156ba2ab52)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9a24b9156ba2ab52)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9a24b9156ba2ab52)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9a24b9156ba2ab52)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9a24b9156ba2ab52)]
    fn reference_9a24b9156ba2ab52(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9a24b9156ba2ab52"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c0537d0caae985c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C0537D0CAAE985C5,
        GROUP_NAME,
        "count_rust_address_0_9_0_c0537d0caae985c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c0537d0caae985c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c0537d0caae985c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c0537d0caae985c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c0537d0caae985c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c0537d0caae985c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c0537d0caae985c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c0537d0caae985c5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c0537d0caae985c5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c0537d0caae985c5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c0537d0caae985c5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c0537d0caae985c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c0537d0caae985c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c0537d0caae985c5)]
    fn rust_c0537d0caae985c5(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c0537d0caae985c5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c0537d0caae985c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C0537D0CAAE985C5,
        GROUP_NAME,
        "count_rust_address_0_9_0_c0537d0caae985c5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c0537d0caae985c5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c0537d0caae985c5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c0537d0caae985c5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c0537d0caae985c5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c0537d0caae985c5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c0537d0caae985c5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c0537d0caae985c5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c0537d0caae985c5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c0537d0caae985c5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c0537d0caae985c5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c0537d0caae985c5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c0537d0caae985c5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c0537d0caae985c5)]
    fn reference_c0537d0caae985c5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c0537d0caae985c5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3940b023dbc42a04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3940B023DBC42A04,
        GROUP_NAME,
        "count_rust_release_0_9_0_3940b023dbc42a04"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3940b023dbc42a04)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3940b023dbc42a04)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3940b023dbc42a04)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3940b023dbc42a04)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3940b023dbc42a04)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3940b023dbc42a04)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3940b023dbc42a04)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3940b023dbc42a04)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3940b023dbc42a04)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3940b023dbc42a04)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3940b023dbc42a04)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3940b023dbc42a04)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3940b023dbc42a04)]
    fn rust_3940b023dbc42a04(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3940b023dbc42a04"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3940b023dbc42a04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3940B023DBC42A04,
        GROUP_NAME,
        "count_rust_release_0_9_0_3940b023dbc42a04"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3940b023dbc42a04)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3940b023dbc42a04)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3940b023dbc42a04)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3940b023dbc42a04)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3940b023dbc42a04)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3940b023dbc42a04)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3940b023dbc42a04)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3940b023dbc42a04)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3940b023dbc42a04)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3940b023dbc42a04)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3940b023dbc42a04)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3940b023dbc42a04)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3940b023dbc42a04)]
    fn reference_3940b023dbc42a04(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3940b023dbc42a04"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bc1e622810808066(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BC1E622810808066,
        GROUP_NAME,
        "count_rust_0_9_1_3_bc1e622810808066"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bc1e622810808066)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bc1e622810808066)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bc1e622810808066)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bc1e622810808066)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bc1e622810808066)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bc1e622810808066)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bc1e622810808066)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bc1e622810808066)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bc1e622810808066)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bc1e622810808066)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bc1e622810808066)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bc1e622810808066)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bc1e622810808066)]
    fn rust_bc1e622810808066(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bc1e622810808066"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bc1e622810808066(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BC1E622810808066,
        GROUP_NAME,
        "count_rust_0_9_1_3_bc1e622810808066"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bc1e622810808066)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bc1e622810808066)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bc1e622810808066)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bc1e622810808066)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bc1e622810808066)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bc1e622810808066)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bc1e622810808066)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bc1e622810808066)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bc1e622810808066)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bc1e622810808066)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bc1e622810808066)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bc1e622810808066)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bc1e622810808066)]
    fn reference_bc1e622810808066(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bc1e622810808066"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_66b5301a7f190141(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_66B5301A7F190141,
        GROUP_NAME,
        "count_rust_a_za_z0_9_66b5301a7f190141"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_66b5301a7f190141)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_66b5301a7f190141)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_66b5301a7f190141)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_66b5301a7f190141)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_66b5301a7f190141)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_66b5301a7f190141)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_66b5301a7f190141)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_66b5301a7f190141)]
    #[bench::space_run(args = (8usize), setup = setup_rust_66b5301a7f190141)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_66b5301a7f190141)]
    #[bench::alternating(args = (10usize), setup = setup_rust_66b5301a7f190141)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_66b5301a7f190141)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_66b5301a7f190141)]
    fn rust_66b5301a7f190141(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_66b5301a7f190141"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_66b5301a7f190141(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_66B5301A7F190141,
        GROUP_NAME,
        "count_rust_a_za_z0_9_66b5301a7f190141"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_66b5301a7f190141)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_66b5301a7f190141)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_66b5301a7f190141)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_66b5301a7f190141)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_66b5301a7f190141)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_66b5301a7f190141)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_66b5301a7f190141)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_66b5301a7f190141)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_66b5301a7f190141)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_66b5301a7f190141)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_66b5301a7f190141)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_66b5301a7f190141)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_66b5301a7f190141)]
    fn reference_66b5301a7f190141(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_66b5301a7f190141"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c5007bde6f6f1706(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C5007BDE6F6F1706, GROUP_NAME, "count_rust_t_a_z_c5007bde6f6f1706")]
    #[bench::empty(args = (0usize), setup = setup_rust_c5007bde6f6f1706)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c5007bde6f6f1706)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c5007bde6f6f1706)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c5007bde6f6f1706)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c5007bde6f6f1706)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c5007bde6f6f1706)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c5007bde6f6f1706)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c5007bde6f6f1706)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c5007bde6f6f1706)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c5007bde6f6f1706)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c5007bde6f6f1706)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c5007bde6f6f1706)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c5007bde6f6f1706)]
    fn rust_c5007bde6f6f1706(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c5007bde6f6f1706"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c5007bde6f6f1706(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C5007BDE6F6F1706,
        GROUP_NAME,
        "count_rust_t_a_z_c5007bde6f6f1706"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c5007bde6f6f1706)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c5007bde6f6f1706)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c5007bde6f6f1706)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c5007bde6f6f1706)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c5007bde6f6f1706)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c5007bde6f6f1706)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c5007bde6f6f1706)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c5007bde6f6f1706)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c5007bde6f6f1706)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c5007bde6f6f1706)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c5007bde6f6f1706)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c5007bde6f6f1706)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c5007bde6f6f1706)]
    fn reference_c5007bde6f6f1706(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c5007bde6f6f1706"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_033261a7d093f608(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_033261A7D093F608, GROUP_NAME, "count_rust_a_z_033261a7d093f608")]
    #[bench::empty(args = (0usize), setup = setup_rust_033261a7d093f608)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_033261a7d093f608)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_033261a7d093f608)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_033261a7d093f608)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_033261a7d093f608)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_033261a7d093f608)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_033261a7d093f608)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_033261a7d093f608)]
    #[bench::space_run(args = (8usize), setup = setup_rust_033261a7d093f608)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_033261a7d093f608)]
    #[bench::alternating(args = (10usize), setup = setup_rust_033261a7d093f608)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_033261a7d093f608)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_033261a7d093f608)]
    fn rust_033261a7d093f608(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_033261a7d093f608"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_033261a7d093f608(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_033261A7D093F608,
        GROUP_NAME,
        "count_rust_a_z_033261a7d093f608"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_033261a7d093f608)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_033261a7d093f608)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_033261a7d093f608)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_033261a7d093f608)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_033261a7d093f608)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_033261a7d093f608)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_033261a7d093f608)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_033261a7d093f608)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_033261a7d093f608)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_033261a7d093f608)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_033261a7d093f608)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_033261a7d093f608)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_033261a7d093f608)]
    fn reference_033261a7d093f608(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_033261a7d093f608"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_598e0ab24fa9e11c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_598E0AB24FA9E11C,
        GROUP_NAME,
        "count_rust_commit_0_9a_f_598e0ab24fa9e11c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_598e0ab24fa9e11c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_598e0ab24fa9e11c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_598e0ab24fa9e11c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_598e0ab24fa9e11c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_598e0ab24fa9e11c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_598e0ab24fa9e11c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_598e0ab24fa9e11c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_598e0ab24fa9e11c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_598e0ab24fa9e11c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_598e0ab24fa9e11c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_598e0ab24fa9e11c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_598e0ab24fa9e11c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_598e0ab24fa9e11c)]
    fn rust_598e0ab24fa9e11c(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_598e0ab24fa9e11c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_598e0ab24fa9e11c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_598E0AB24FA9E11C,
        GROUP_NAME,
        "count_rust_commit_0_9a_f_598e0ab24fa9e11c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_598e0ab24fa9e11c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_598e0ab24fa9e11c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_598e0ab24fa9e11c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_598e0ab24fa9e11c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_598e0ab24fa9e11c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_598e0ab24fa9e11c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_598e0ab24fa9e11c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_598e0ab24fa9e11c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_598e0ab24fa9e11c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_598e0ab24fa9e11c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_598e0ab24fa9e11c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_598e0ab24fa9e11c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_598e0ab24fa9e11c)]
    fn reference_598e0ab24fa9e11c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_598e0ab24fa9e11c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8c778e1374dd3fd9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8C778E1374DD3FD9,
        GROUP_NAME,
        "count_rust_qlen_0_9_8c778e1374dd3fd9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8c778e1374dd3fd9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8c778e1374dd3fd9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8c778e1374dd3fd9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8c778e1374dd3fd9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8c778e1374dd3fd9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8c778e1374dd3fd9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8c778e1374dd3fd9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8c778e1374dd3fd9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8c778e1374dd3fd9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8c778e1374dd3fd9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8c778e1374dd3fd9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8c778e1374dd3fd9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8c778e1374dd3fd9)]
    fn rust_8c778e1374dd3fd9(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8c778e1374dd3fd9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8c778e1374dd3fd9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8C778E1374DD3FD9,
        GROUP_NAME,
        "count_rust_qlen_0_9_8c778e1374dd3fd9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8c778e1374dd3fd9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8c778e1374dd3fd9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8c778e1374dd3fd9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8c778e1374dd3fd9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8c778e1374dd3fd9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8c778e1374dd3fd9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8c778e1374dd3fd9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8c778e1374dd3fd9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8c778e1374dd3fd9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8c778e1374dd3fd9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8c778e1374dd3fd9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8c778e1374dd3fd9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8c778e1374dd3fd9)]
    fn reference_8c778e1374dd3fd9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8c778e1374dd3fd9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9b6a99e848679720(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9B6A99E848679720,
        GROUP_NAME,
        "count_rust_total_elements_0_9_9b6a99e848679720"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9b6a99e848679720)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9b6a99e848679720)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9b6a99e848679720)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9b6a99e848679720)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9b6a99e848679720)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9b6a99e848679720)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9b6a99e848679720)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9b6a99e848679720)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9b6a99e848679720)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9b6a99e848679720)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9b6a99e848679720)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9b6a99e848679720)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9b6a99e848679720)]
    fn rust_9b6a99e848679720(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9b6a99e848679720"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9b6a99e848679720(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9B6A99E848679720,
        GROUP_NAME,
        "count_rust_total_elements_0_9_9b6a99e848679720"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9b6a99e848679720)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9b6a99e848679720)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9b6a99e848679720)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9b6a99e848679720)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9b6a99e848679720)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9b6a99e848679720)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9b6a99e848679720)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9b6a99e848679720)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9b6a99e848679720)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9b6a99e848679720)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9b6a99e848679720)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9b6a99e848679720)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9b6a99e848679720)]
    fn reference_9b6a99e848679720(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9b6a99e848679720"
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
                criterion::BenchmarkId::new(RUST_188EC76BD9F656A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_188ec76bd9f656a1(regime);
                    bencher.iter(|| rust_188ec76bd9f656a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_188EC76BD9F656A1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_188ec76bd9f656a1(regime);
                    bencher.iter(|| reference_188ec76bd9f656a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7A31E8FF06537709.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7a31e8ff06537709(regime);
                    bencher.iter(|| rust_7a31e8ff06537709(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A31E8FF06537709.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a31e8ff06537709(regime);
                    bencher.iter(|| reference_7a31e8ff06537709(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DB0393A80AD1903B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_db0393a80ad1903b(regime);
                    bencher.iter(|| rust_db0393a80ad1903b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DB0393A80AD1903B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_db0393a80ad1903b(regime);
                    bencher.iter(|| reference_db0393a80ad1903b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EFD7B6CC393B5B7E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_efd7b6cc393b5b7e(regime);
                    bencher.iter(|| rust_efd7b6cc393b5b7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EFD7B6CC393B5B7E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_efd7b6cc393b5b7e(regime);
                    bencher.iter(|| reference_efd7b6cc393b5b7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5BB63A1929792679.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5bb63a1929792679(regime);
                    bencher.iter(|| rust_5bb63a1929792679(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5BB63A1929792679.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5bb63a1929792679(regime);
                    bencher.iter(|| reference_5bb63a1929792679(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C8701E4F23F4BA44.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c8701e4f23f4ba44(regime);
                    bencher.iter(|| rust_c8701e4f23f4ba44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C8701E4F23F4BA44.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c8701e4f23f4ba44(regime);
                    bencher.iter(|| reference_c8701e4f23f4ba44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3B96558D85F6312D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3b96558d85f6312d(regime);
                    bencher.iter(|| rust_3b96558d85f6312d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3B96558D85F6312D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3b96558d85f6312d(regime);
                    bencher.iter(|| reference_3b96558d85f6312d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_10AE1E7F0949F722.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_10ae1e7f0949f722(regime);
                    bencher.iter(|| rust_10ae1e7f0949f722(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_10AE1E7F0949F722.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_10ae1e7f0949f722(regime);
                    bencher.iter(|| reference_10ae1e7f0949f722(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1EFB8DD6478F09F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1efb8dd6478f09f7(regime);
                    bencher.iter(|| rust_1efb8dd6478f09f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1EFB8DD6478F09F7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1efb8dd6478f09f7(regime);
                    bencher.iter(|| reference_1efb8dd6478f09f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2F2A11675D8AAD6C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2f2a11675d8aad6c(regime);
                    bencher.iter(|| rust_2f2a11675d8aad6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F2A11675D8AAD6C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f2a11675d8aad6c(regime);
                    bencher.iter(|| reference_2f2a11675d8aad6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8E37EC0342FCE6F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8e37ec0342fce6f4(regime);
                    bencher.iter(|| rust_8e37ec0342fce6f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8E37EC0342FCE6F4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8e37ec0342fce6f4(regime);
                    bencher.iter(|| reference_8e37ec0342fce6f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BB3841244DB6C1CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bb3841244db6c1ce(regime);
                    bencher.iter(|| rust_bb3841244db6c1ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BB3841244DB6C1CE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bb3841244db6c1ce(regime);
                    bencher.iter(|| reference_bb3841244db6c1ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4838FE3CBF0D7E1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4838fe3cbf0d7e1f(regime);
                    bencher.iter(|| rust_4838fe3cbf0d7e1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4838FE3CBF0D7E1F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4838fe3cbf0d7e1f(regime);
                    bencher.iter(|| reference_4838fe3cbf0d7e1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7DFFDF7B82E37F4D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7dffdf7b82e37f4d(regime);
                    bencher.iter(|| rust_7dffdf7b82e37f4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7DFFDF7B82E37F4D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7dffdf7b82e37f4d(regime);
                    bencher.iter(|| reference_7dffdf7b82e37f4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6A3433A46BAEC0B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6a3433a46baec0b2(regime);
                    bencher.iter(|| rust_6a3433a46baec0b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A3433A46BAEC0B2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a3433a46baec0b2(regime);
                    bencher.iter(|| reference_6a3433a46baec0b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_833C93AAE91E4D85.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_833c93aae91e4d85(regime);
                    bencher.iter(|| rust_833c93aae91e4d85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_833C93AAE91E4D85.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_833c93aae91e4d85(regime);
                    bencher.iter(|| reference_833c93aae91e4d85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_993C248579E58301.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_993c248579e58301(regime);
                    bencher.iter(|| rust_993c248579e58301(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_993C248579E58301.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_993c248579e58301(regime);
                    bencher.iter(|| reference_993c248579e58301(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CDD3A6DEECD188BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cdd3a6deecd188bc(regime);
                    bencher.iter(|| rust_cdd3a6deecd188bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CDD3A6DEECD188BC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cdd3a6deecd188bc(regime);
                    bencher.iter(|| reference_cdd3a6deecd188bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E1F14DF2D8201B87.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e1f14df2d8201b87(regime);
                    bencher.iter(|| rust_e1f14df2d8201b87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E1F14DF2D8201B87.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e1f14df2d8201b87(regime);
                    bencher.iter(|| reference_e1f14df2d8201b87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A4437961B2770ACE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a4437961b2770ace(regime);
                    bencher.iter(|| rust_a4437961b2770ace(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A4437961B2770ACE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a4437961b2770ace(regime);
                    bencher.iter(|| reference_a4437961b2770ace(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BB1C6993F5366B4E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bb1c6993f5366b4e(regime);
                    bencher.iter(|| rust_bb1c6993f5366b4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BB1C6993F5366B4E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bb1c6993f5366b4e(regime);
                    bencher.iter(|| reference_bb1c6993f5366b4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1F6C192B6EDC5B86.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1f6c192b6edc5b86(regime);
                    bencher.iter(|| rust_1f6c192b6edc5b86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1F6C192B6EDC5B86.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1f6c192b6edc5b86(regime);
                    bencher.iter(|| reference_1f6c192b6edc5b86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9A24B9156BA2AB52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9a24b9156ba2ab52(regime);
                    bencher.iter(|| rust_9a24b9156ba2ab52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9A24B9156BA2AB52.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9a24b9156ba2ab52(regime);
                    bencher.iter(|| reference_9a24b9156ba2ab52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C0537D0CAAE985C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c0537d0caae985c5(regime);
                    bencher.iter(|| rust_c0537d0caae985c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C0537D0CAAE985C5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c0537d0caae985c5(regime);
                    bencher.iter(|| reference_c0537d0caae985c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3940B023DBC42A04.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3940b023dbc42a04(regime);
                    bencher.iter(|| rust_3940b023dbc42a04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3940B023DBC42A04.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3940b023dbc42a04(regime);
                    bencher.iter(|| reference_3940b023dbc42a04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BC1E622810808066.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bc1e622810808066(regime);
                    bencher.iter(|| rust_bc1e622810808066(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BC1E622810808066.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bc1e622810808066(regime);
                    bencher.iter(|| reference_bc1e622810808066(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_66B5301A7F190141.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_66b5301a7f190141(regime);
                    bencher.iter(|| rust_66b5301a7f190141(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_66B5301A7F190141.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_66b5301a7f190141(regime);
                    bencher.iter(|| reference_66b5301a7f190141(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C5007BDE6F6F1706.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c5007bde6f6f1706(regime);
                    bencher.iter(|| rust_c5007bde6f6f1706(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C5007BDE6F6F1706.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c5007bde6f6f1706(regime);
                    bencher.iter(|| reference_c5007bde6f6f1706(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_033261A7D093F608.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_033261a7d093f608(regime);
                    bencher.iter(|| rust_033261a7d093f608(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_033261A7D093F608.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_033261a7d093f608(regime);
                    bencher.iter(|| reference_033261a7d093f608(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_598E0AB24FA9E11C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_598e0ab24fa9e11c(regime);
                    bencher.iter(|| rust_598e0ab24fa9e11c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_598E0AB24FA9E11C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_598e0ab24fa9e11c(regime);
                    bencher.iter(|| reference_598e0ab24fa9e11c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8C778E1374DD3FD9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8c778e1374dd3fd9(regime);
                    bencher.iter(|| rust_8c778e1374dd3fd9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8C778E1374DD3FD9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8c778e1374dd3fd9(regime);
                    bencher.iter(|| reference_8c778e1374dd3fd9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9B6A99E848679720.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9b6a99e848679720(regime);
                    bencher.iter(|| rust_9b6a99e848679720(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9B6A99E848679720.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9b6a99e848679720(regime);
                    bencher.iter(|| reference_9b6a99e848679720(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_188EC76BD9F656A1 , REFERENCE_188EC76BD9F656A1 , RUST_7A31E8FF06537709 , REFERENCE_7A31E8FF06537709 , RUST_DB0393A80AD1903B , REFERENCE_DB0393A80AD1903B , RUST_EFD7B6CC393B5B7E , REFERENCE_EFD7B6CC393B5B7E , RUST_5BB63A1929792679 , REFERENCE_5BB63A1929792679 , RUST_C8701E4F23F4BA44 , REFERENCE_C8701E4F23F4BA44 , RUST_3B96558D85F6312D , REFERENCE_3B96558D85F6312D , RUST_10AE1E7F0949F722 , REFERENCE_10AE1E7F0949F722 , RUST_1EFB8DD6478F09F7 , REFERENCE_1EFB8DD6478F09F7 , RUST_2F2A11675D8AAD6C , REFERENCE_2F2A11675D8AAD6C , RUST_8E37EC0342FCE6F4 , REFERENCE_8E37EC0342FCE6F4 , RUST_BB3841244DB6C1CE , REFERENCE_BB3841244DB6C1CE , RUST_4838FE3CBF0D7E1F , REFERENCE_4838FE3CBF0D7E1F , RUST_7DFFDF7B82E37F4D , REFERENCE_7DFFDF7B82E37F4D , RUST_6A3433A46BAEC0B2 , REFERENCE_6A3433A46BAEC0B2 , RUST_833C93AAE91E4D85 , REFERENCE_833C93AAE91E4D85 , RUST_993C248579E58301 , REFERENCE_993C248579E58301 , RUST_CDD3A6DEECD188BC , REFERENCE_CDD3A6DEECD188BC , RUST_E1F14DF2D8201B87 , REFERENCE_E1F14DF2D8201B87 , RUST_A4437961B2770ACE , REFERENCE_A4437961B2770ACE , RUST_BB1C6993F5366B4E , REFERENCE_BB1C6993F5366B4E , RUST_1F6C192B6EDC5B86 , REFERENCE_1F6C192B6EDC5B86 , RUST_9A24B9156BA2AB52 , REFERENCE_9A24B9156BA2AB52 , RUST_C0537D0CAAE985C5 , REFERENCE_C0537D0CAAE985C5 , RUST_3940B023DBC42A04 , REFERENCE_3940B023DBC42A04 , RUST_BC1E622810808066 , REFERENCE_BC1E622810808066 , RUST_66B5301A7F190141 , REFERENCE_66B5301A7F190141 , RUST_C5007BDE6F6F1706 , REFERENCE_C5007BDE6F6F1706 , RUST_033261A7D093F608 , REFERENCE_033261A7D093F608 , RUST_598E0AB24FA9E11C , REFERENCE_598E0AB24FA9E11C , RUST_8C778E1374DD3FD9 , REFERENCE_8C778E1374DD3FD9 , RUST_9B6A99E848679720 , REFERENCE_9B6A99E848679720] , } , } ,);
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
