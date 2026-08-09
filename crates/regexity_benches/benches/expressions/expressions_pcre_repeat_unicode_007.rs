//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_007";
regexity::regex!(
    Native0,
    "(1Password)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(1Password)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(mirall)/(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(mirall)/(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "(SLBrowser)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "(SLBrowser)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "(CravingExplorer)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "(CravingExplorer)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "(BrowseX) \\((\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "(BrowseX) \\((\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "(RobloxApp)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "(RobloxApp)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "(Config)/(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(Config)/(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "(YaSearchBrowser)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "(YaSearchBrowser)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "(Unique)/(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(Unique)/(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "(QuarkPC)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "(QuarkPC)/(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "(MiuiBrowser)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "(MiuiBrowser)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "(Mint Browser)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "(Mint Browser)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "(Whale)/(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "(Whale)/(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "(Kurio)\\/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "(Kurio)\\/(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "(PingdomTMS)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "(PingdomTMS)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "(ADG)/(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "(ADG)/(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "(AtContent)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "(AtContent)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "(Comodo_Dragon)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "(Comodo_Dragon)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "(Agency)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "(Agency)/(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "(PhantomJS)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "(PhantomJS)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "(PyAMF)/(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "(PyAMF)/(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "(YaBrowser)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "(YaBrowser)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "(RIM Tablet OS) (\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "(RIM Tablet OS) (\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "(musical_ly) app_version\\/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "(musical_ly) app_version\\/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "(arcgis-workforce)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "(arcgis-workforce)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "(Quark)/(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "(Quark)/(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "(QtWebEngine)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "(QtWebEngine)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "(Transmit)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "(Transmit)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "(Firefox)/(\\d+)\\.(\\d+) Basilisk/(\\d+)",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "(Firefox)/(\\d+)\\.(\\d+) Basilisk/(\\d+)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "(Ghost)/(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "(Ghost)/(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "(weibo)__(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "(weibo)__(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "(Slack_SSB)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "(Slack_SSB)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 753usize,
        id: "3a95696382efbc69",
        pattern: "(1Password)/(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 3148usize,
        id: "3ea188f047326fa0",
        pattern: "(mirall)/(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 2147usize,
        id: "3ef1759a5568b3c4",
        pattern: "(SLBrowser)/(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 1903usize,
        id: "4188fe54a7657708",
        pattern: "(CravingExplorer)/(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 1856usize,
        id: "498f7925a6a89e52",
        pattern: "(BrowseX) \\((\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 2133usize,
        id: "4aa3dee4461ba67c",
        pattern: "(RobloxApp)/(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 1900usize,
        id: "4f5b8ef693f5ff23",
        pattern: "(Config)/(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 2268usize,
        id: "540614be6d46cd51",
        pattern: "(YaSearchBrowser)/(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 2221usize,
        id: "6303058db16844c0",
        pattern: "(Unique)/(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 2118usize,
        id: "630f614c6adf2236",
        pattern: "(QuarkPC)/(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 2029usize,
        id: "675378c6cec2874f",
        pattern: "(MiuiBrowser)/(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 2028usize,
        id: "6c1573a30bcc9571",
        pattern: "(Mint Browser)/(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 2243usize,
        id: "724de43c676a5bbc",
        pattern: "(Whale)/(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 2003usize,
        id: "7a1d8ae3cf704795",
        pattern: "(Kurio)\\/(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 2090usize,
        id: "7c0d23154bd50589",
        pattern: "(PingdomTMS)/(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 1796usize,
        id: "7eb5819b7bdc4bf9",
        pattern: "(ADG)/(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 1836usize,
        id: "8c5784af38b47ed5",
        pattern: "(AtContent)/(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 1899usize,
        id: "8d8dff32061dc476",
        pattern: "(Comodo_Dragon)/(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 1814usize,
        id: "948d830e01881bec",
        pattern: "(Agency)/(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 2088usize,
        id: "9926bdc5bbb04d11",
        pattern: "(PhantomJS)/(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 2108usize,
        id: "9cdcbb7402479aec",
        pattern: "(PyAMF)/(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 2267usize,
        id: "9e8dcbdec2401385",
        pattern: "(YaBrowser)/(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 2126usize,
        id: "a255338376288f06",
        pattern: "(RIM Tablet OS) (\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 3150usize,
        id: "a57e7b95496eac49",
        pattern: "(musical_ly) app_version\\/(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 3002usize,
        id: "a61e6bd16b3626d1",
        pattern: "(arcgis-workforce)/(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 2117usize,
        id: "bee8b3da2493926d",
        pattern: "(Quark)/(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 2116usize,
        id: "bf9c18122860d206",
        pattern: "(QtWebEngine)/(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 2197usize,
        id: "bfed885ce4762af9",
        pattern: "(Transmit)/(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 1948usize,
        id: "c5b96024b10949b5",
        pattern: "(Firefox)/(\\d+)\\.(\\d+) Basilisk/(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 1961usize,
        id: "c64237ecaa11122a",
        pattern: "(Ghost)/(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 3242usize,
        id: "ddfa50a15f2cd2b2",
        pattern: "(weibo)__(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 2165usize,
        id: "e18cb5dea118a176",
        pattern: "(Slack_SSB)/(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
    fn setup_native_3a95696382efbc69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3A95696382EFBC69,
        GROUP_NAME,
        "count_pcre_1password_d_d_d_3a95696382efbc69"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3a95696382efbc69)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3a95696382efbc69)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3a95696382efbc69)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3a95696382efbc69)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3a95696382efbc69)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3a95696382efbc69)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3a95696382efbc69)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3a95696382efbc69)]
    #[bench::space_run(args = (8usize), setup = setup_native_3a95696382efbc69)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3a95696382efbc69)]
    #[bench::alternating(args = (10usize), setup = setup_native_3a95696382efbc69)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3a95696382efbc69)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3a95696382efbc69)]
    fn native_3a95696382efbc69(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3a95696382efbc69"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3a95696382efbc69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3A95696382EFBC69,
        GROUP_NAME,
        "count_rust_1password_d_d_d_3a95696382efbc69"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3a95696382efbc69)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3a95696382efbc69)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3a95696382efbc69)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3a95696382efbc69)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3a95696382efbc69)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3a95696382efbc69)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3a95696382efbc69)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3a95696382efbc69)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3a95696382efbc69)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3a95696382efbc69)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3a95696382efbc69)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3a95696382efbc69)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3a95696382efbc69)]
    fn rust_3a95696382efbc69(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3a95696382efbc69"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3a95696382efbc69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3A95696382EFBC69,
        GROUP_NAME,
        "count_rust_1password_d_d_d_3a95696382efbc69"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3a95696382efbc69)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3a95696382efbc69)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3a95696382efbc69)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3a95696382efbc69)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3a95696382efbc69)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3a95696382efbc69)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3a95696382efbc69)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3a95696382efbc69)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3a95696382efbc69)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3a95696382efbc69)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3a95696382efbc69)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3a95696382efbc69)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3a95696382efbc69)]
    fn reference_3a95696382efbc69(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3a95696382efbc69"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3ea188f047326fa0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3EA188F047326FA0,
        GROUP_NAME,
        "count_pcre_mirall_d_d_d_3ea188f047326fa0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3ea188f047326fa0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3ea188f047326fa0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3ea188f047326fa0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3ea188f047326fa0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3ea188f047326fa0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3ea188f047326fa0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3ea188f047326fa0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3ea188f047326fa0)]
    #[bench::space_run(args = (8usize), setup = setup_native_3ea188f047326fa0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3ea188f047326fa0)]
    #[bench::alternating(args = (10usize), setup = setup_native_3ea188f047326fa0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3ea188f047326fa0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3ea188f047326fa0)]
    fn native_3ea188f047326fa0(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3ea188f047326fa0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3ea188f047326fa0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3EA188F047326FA0,
        GROUP_NAME,
        "count_rust_mirall_d_d_d_3ea188f047326fa0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3ea188f047326fa0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3ea188f047326fa0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3ea188f047326fa0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3ea188f047326fa0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3ea188f047326fa0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3ea188f047326fa0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3ea188f047326fa0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3ea188f047326fa0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3ea188f047326fa0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3ea188f047326fa0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3ea188f047326fa0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3ea188f047326fa0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3ea188f047326fa0)]
    fn rust_3ea188f047326fa0(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3ea188f047326fa0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3ea188f047326fa0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3EA188F047326FA0,
        GROUP_NAME,
        "count_rust_mirall_d_d_d_3ea188f047326fa0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3ea188f047326fa0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3ea188f047326fa0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3ea188f047326fa0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3ea188f047326fa0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3ea188f047326fa0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3ea188f047326fa0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3ea188f047326fa0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3ea188f047326fa0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3ea188f047326fa0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3ea188f047326fa0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3ea188f047326fa0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3ea188f047326fa0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3ea188f047326fa0)]
    fn reference_3ea188f047326fa0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3ea188f047326fa0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3ef1759a5568b3c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3EF1759A5568B3C4,
        GROUP_NAME,
        "count_pcre_slbrowser_d_d_d_3ef1759a5568b3c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3ef1759a5568b3c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3ef1759a5568b3c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3ef1759a5568b3c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3ef1759a5568b3c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3ef1759a5568b3c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3ef1759a5568b3c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3ef1759a5568b3c4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3ef1759a5568b3c4)]
    #[bench::space_run(args = (8usize), setup = setup_native_3ef1759a5568b3c4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3ef1759a5568b3c4)]
    #[bench::alternating(args = (10usize), setup = setup_native_3ef1759a5568b3c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3ef1759a5568b3c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3ef1759a5568b3c4)]
    fn native_3ef1759a5568b3c4(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3ef1759a5568b3c4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3ef1759a5568b3c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3EF1759A5568B3C4,
        GROUP_NAME,
        "count_rust_slbrowser_d_d_d_3ef1759a5568b3c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3ef1759a5568b3c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3ef1759a5568b3c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3ef1759a5568b3c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3ef1759a5568b3c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3ef1759a5568b3c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3ef1759a5568b3c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3ef1759a5568b3c4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3ef1759a5568b3c4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3ef1759a5568b3c4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3ef1759a5568b3c4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3ef1759a5568b3c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3ef1759a5568b3c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3ef1759a5568b3c4)]
    fn rust_3ef1759a5568b3c4(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3ef1759a5568b3c4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3ef1759a5568b3c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3EF1759A5568B3C4,
        GROUP_NAME,
        "count_rust_slbrowser_d_d_d_3ef1759a5568b3c4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3ef1759a5568b3c4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3ef1759a5568b3c4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3ef1759a5568b3c4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3ef1759a5568b3c4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3ef1759a5568b3c4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3ef1759a5568b3c4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3ef1759a5568b3c4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3ef1759a5568b3c4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3ef1759a5568b3c4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3ef1759a5568b3c4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3ef1759a5568b3c4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3ef1759a5568b3c4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3ef1759a5568b3c4)]
    fn reference_3ef1759a5568b3c4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3ef1759a5568b3c4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4188fe54a7657708(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4188FE54A7657708,
        GROUP_NAME,
        "count_pcre_cravingexplorer_d_d_d_4188fe54a7657708"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4188fe54a7657708)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4188fe54a7657708)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4188fe54a7657708)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4188fe54a7657708)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4188fe54a7657708)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4188fe54a7657708)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4188fe54a7657708)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4188fe54a7657708)]
    #[bench::space_run(args = (8usize), setup = setup_native_4188fe54a7657708)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4188fe54a7657708)]
    #[bench::alternating(args = (10usize), setup = setup_native_4188fe54a7657708)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4188fe54a7657708)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4188fe54a7657708)]
    fn native_4188fe54a7657708(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4188fe54a7657708"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4188fe54a7657708(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4188FE54A7657708,
        GROUP_NAME,
        "count_rust_cravingexplorer_d_d_d_4188fe54a7657708"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4188fe54a7657708)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4188fe54a7657708)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4188fe54a7657708)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4188fe54a7657708)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4188fe54a7657708)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4188fe54a7657708)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4188fe54a7657708)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4188fe54a7657708)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4188fe54a7657708)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4188fe54a7657708)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4188fe54a7657708)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4188fe54a7657708)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4188fe54a7657708)]
    fn rust_4188fe54a7657708(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4188fe54a7657708"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4188fe54a7657708(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4188FE54A7657708,
        GROUP_NAME,
        "count_rust_cravingexplorer_d_d_d_4188fe54a7657708"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4188fe54a7657708)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4188fe54a7657708)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4188fe54a7657708)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4188fe54a7657708)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4188fe54a7657708)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4188fe54a7657708)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4188fe54a7657708)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4188fe54a7657708)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4188fe54a7657708)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4188fe54a7657708)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4188fe54a7657708)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4188fe54a7657708)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4188fe54a7657708)]
    fn reference_4188fe54a7657708(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4188fe54a7657708"
        );
        std::hint::black_box(result)
    }
    fn setup_native_498f7925a6a89e52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_498F7925A6A89E52,
        GROUP_NAME,
        "count_pcre_browsex_d_d_d_498f7925a6a89e52"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_498f7925a6a89e52)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_498f7925a6a89e52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_498f7925a6a89e52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_498f7925a6a89e52)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_498f7925a6a89e52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_498f7925a6a89e52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_498f7925a6a89e52)]
    #[bench::zero_run(args = (7usize), setup = setup_native_498f7925a6a89e52)]
    #[bench::space_run(args = (8usize), setup = setup_native_498f7925a6a89e52)]
    #[bench::newline_run(args = (9usize), setup = setup_native_498f7925a6a89e52)]
    #[bench::alternating(args = (10usize), setup = setup_native_498f7925a6a89e52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_498f7925a6a89e52)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_498f7925a6a89e52)]
    fn native_498f7925a6a89e52(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_498f7925a6a89e52"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_498f7925a6a89e52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_498F7925A6A89E52,
        GROUP_NAME,
        "count_rust_browsex_d_d_d_498f7925a6a89e52"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_498f7925a6a89e52)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_498f7925a6a89e52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_498f7925a6a89e52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_498f7925a6a89e52)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_498f7925a6a89e52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_498f7925a6a89e52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_498f7925a6a89e52)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_498f7925a6a89e52)]
    #[bench::space_run(args = (8usize), setup = setup_rust_498f7925a6a89e52)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_498f7925a6a89e52)]
    #[bench::alternating(args = (10usize), setup = setup_rust_498f7925a6a89e52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_498f7925a6a89e52)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_498f7925a6a89e52)]
    fn rust_498f7925a6a89e52(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_498f7925a6a89e52"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_498f7925a6a89e52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_498F7925A6A89E52,
        GROUP_NAME,
        "count_rust_browsex_d_d_d_498f7925a6a89e52"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_498f7925a6a89e52)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_498f7925a6a89e52)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_498f7925a6a89e52)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_498f7925a6a89e52)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_498f7925a6a89e52)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_498f7925a6a89e52)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_498f7925a6a89e52)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_498f7925a6a89e52)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_498f7925a6a89e52)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_498f7925a6a89e52)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_498f7925a6a89e52)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_498f7925a6a89e52)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_498f7925a6a89e52)]
    fn reference_498f7925a6a89e52(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_498f7925a6a89e52"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4aa3dee4461ba67c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4AA3DEE4461BA67C,
        GROUP_NAME,
        "count_pcre_robloxapp_d_d_d_4aa3dee4461ba67c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4aa3dee4461ba67c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4aa3dee4461ba67c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4aa3dee4461ba67c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4aa3dee4461ba67c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4aa3dee4461ba67c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4aa3dee4461ba67c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4aa3dee4461ba67c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4aa3dee4461ba67c)]
    #[bench::space_run(args = (8usize), setup = setup_native_4aa3dee4461ba67c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4aa3dee4461ba67c)]
    #[bench::alternating(args = (10usize), setup = setup_native_4aa3dee4461ba67c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4aa3dee4461ba67c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4aa3dee4461ba67c)]
    fn native_4aa3dee4461ba67c(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4aa3dee4461ba67c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4aa3dee4461ba67c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4AA3DEE4461BA67C,
        GROUP_NAME,
        "count_rust_robloxapp_d_d_d_4aa3dee4461ba67c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4aa3dee4461ba67c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4aa3dee4461ba67c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4aa3dee4461ba67c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4aa3dee4461ba67c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4aa3dee4461ba67c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4aa3dee4461ba67c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4aa3dee4461ba67c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4aa3dee4461ba67c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4aa3dee4461ba67c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4aa3dee4461ba67c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4aa3dee4461ba67c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4aa3dee4461ba67c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4aa3dee4461ba67c)]
    fn rust_4aa3dee4461ba67c(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4aa3dee4461ba67c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4aa3dee4461ba67c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4AA3DEE4461BA67C,
        GROUP_NAME,
        "count_rust_robloxapp_d_d_d_4aa3dee4461ba67c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4aa3dee4461ba67c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4aa3dee4461ba67c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4aa3dee4461ba67c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4aa3dee4461ba67c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4aa3dee4461ba67c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4aa3dee4461ba67c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4aa3dee4461ba67c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4aa3dee4461ba67c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4aa3dee4461ba67c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4aa3dee4461ba67c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4aa3dee4461ba67c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4aa3dee4461ba67c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4aa3dee4461ba67c)]
    fn reference_4aa3dee4461ba67c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4aa3dee4461ba67c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4f5b8ef693f5ff23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4F5B8EF693F5FF23,
        GROUP_NAME,
        "count_pcre_config_d_d_d_4f5b8ef693f5ff23"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4f5b8ef693f5ff23)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4f5b8ef693f5ff23)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4f5b8ef693f5ff23)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4f5b8ef693f5ff23)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4f5b8ef693f5ff23)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4f5b8ef693f5ff23)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4f5b8ef693f5ff23)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4f5b8ef693f5ff23)]
    #[bench::space_run(args = (8usize), setup = setup_native_4f5b8ef693f5ff23)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4f5b8ef693f5ff23)]
    #[bench::alternating(args = (10usize), setup = setup_native_4f5b8ef693f5ff23)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4f5b8ef693f5ff23)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4f5b8ef693f5ff23)]
    fn native_4f5b8ef693f5ff23(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4f5b8ef693f5ff23"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4f5b8ef693f5ff23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4F5B8EF693F5FF23,
        GROUP_NAME,
        "count_rust_config_d_d_d_4f5b8ef693f5ff23"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4f5b8ef693f5ff23)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4f5b8ef693f5ff23)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4f5b8ef693f5ff23)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4f5b8ef693f5ff23)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4f5b8ef693f5ff23)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4f5b8ef693f5ff23)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4f5b8ef693f5ff23)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4f5b8ef693f5ff23)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4f5b8ef693f5ff23)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4f5b8ef693f5ff23)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4f5b8ef693f5ff23)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4f5b8ef693f5ff23)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4f5b8ef693f5ff23)]
    fn rust_4f5b8ef693f5ff23(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4f5b8ef693f5ff23"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4f5b8ef693f5ff23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4F5B8EF693F5FF23,
        GROUP_NAME,
        "count_rust_config_d_d_d_4f5b8ef693f5ff23"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4f5b8ef693f5ff23)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4f5b8ef693f5ff23)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4f5b8ef693f5ff23)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4f5b8ef693f5ff23)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4f5b8ef693f5ff23)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4f5b8ef693f5ff23)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4f5b8ef693f5ff23)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4f5b8ef693f5ff23)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4f5b8ef693f5ff23)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4f5b8ef693f5ff23)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4f5b8ef693f5ff23)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4f5b8ef693f5ff23)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4f5b8ef693f5ff23)]
    fn reference_4f5b8ef693f5ff23(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4f5b8ef693f5ff23"
        );
        std::hint::black_box(result)
    }
    fn setup_native_540614be6d46cd51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_540614BE6D46CD51,
        GROUP_NAME,
        "count_pcre_yasearchbrowser_d_d_d_540614be6d46cd51"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_540614be6d46cd51)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_540614be6d46cd51)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_540614be6d46cd51)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_540614be6d46cd51)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_540614be6d46cd51)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_540614be6d46cd51)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_540614be6d46cd51)]
    #[bench::zero_run(args = (7usize), setup = setup_native_540614be6d46cd51)]
    #[bench::space_run(args = (8usize), setup = setup_native_540614be6d46cd51)]
    #[bench::newline_run(args = (9usize), setup = setup_native_540614be6d46cd51)]
    #[bench::alternating(args = (10usize), setup = setup_native_540614be6d46cd51)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_540614be6d46cd51)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_540614be6d46cd51)]
    fn native_540614be6d46cd51(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_540614be6d46cd51"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_540614be6d46cd51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_540614BE6D46CD51,
        GROUP_NAME,
        "count_rust_yasearchbrowser_d_d_d_540614be6d46cd51"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_540614be6d46cd51)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_540614be6d46cd51)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_540614be6d46cd51)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_540614be6d46cd51)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_540614be6d46cd51)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_540614be6d46cd51)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_540614be6d46cd51)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_540614be6d46cd51)]
    #[bench::space_run(args = (8usize), setup = setup_rust_540614be6d46cd51)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_540614be6d46cd51)]
    #[bench::alternating(args = (10usize), setup = setup_rust_540614be6d46cd51)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_540614be6d46cd51)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_540614be6d46cd51)]
    fn rust_540614be6d46cd51(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_540614be6d46cd51"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_540614be6d46cd51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_540614BE6D46CD51,
        GROUP_NAME,
        "count_rust_yasearchbrowser_d_d_d_540614be6d46cd51"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_540614be6d46cd51)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_540614be6d46cd51)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_540614be6d46cd51)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_540614be6d46cd51)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_540614be6d46cd51)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_540614be6d46cd51)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_540614be6d46cd51)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_540614be6d46cd51)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_540614be6d46cd51)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_540614be6d46cd51)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_540614be6d46cd51)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_540614be6d46cd51)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_540614be6d46cd51)]
    fn reference_540614be6d46cd51(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_540614be6d46cd51"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6303058db16844c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6303058DB16844C0,
        GROUP_NAME,
        "count_pcre_unique_d_d_d_6303058db16844c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6303058db16844c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6303058db16844c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6303058db16844c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6303058db16844c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6303058db16844c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6303058db16844c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6303058db16844c0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6303058db16844c0)]
    #[bench::space_run(args = (8usize), setup = setup_native_6303058db16844c0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6303058db16844c0)]
    #[bench::alternating(args = (10usize), setup = setup_native_6303058db16844c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6303058db16844c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6303058db16844c0)]
    fn native_6303058db16844c0(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6303058db16844c0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6303058db16844c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6303058DB16844C0,
        GROUP_NAME,
        "count_rust_unique_d_d_d_6303058db16844c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6303058db16844c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6303058db16844c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6303058db16844c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6303058db16844c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6303058db16844c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6303058db16844c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6303058db16844c0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6303058db16844c0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6303058db16844c0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6303058db16844c0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6303058db16844c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6303058db16844c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6303058db16844c0)]
    fn rust_6303058db16844c0(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6303058db16844c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6303058db16844c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6303058DB16844C0,
        GROUP_NAME,
        "count_rust_unique_d_d_d_6303058db16844c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6303058db16844c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6303058db16844c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6303058db16844c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6303058db16844c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6303058db16844c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6303058db16844c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6303058db16844c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6303058db16844c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6303058db16844c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6303058db16844c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6303058db16844c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6303058db16844c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6303058db16844c0)]
    fn reference_6303058db16844c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6303058db16844c0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_630f614c6adf2236(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_630F614C6ADF2236,
        GROUP_NAME,
        "count_pcre_quarkpc_d_d_d_630f614c6adf2236"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_630f614c6adf2236)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_630f614c6adf2236)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_630f614c6adf2236)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_630f614c6adf2236)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_630f614c6adf2236)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_630f614c6adf2236)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_630f614c6adf2236)]
    #[bench::zero_run(args = (7usize), setup = setup_native_630f614c6adf2236)]
    #[bench::space_run(args = (8usize), setup = setup_native_630f614c6adf2236)]
    #[bench::newline_run(args = (9usize), setup = setup_native_630f614c6adf2236)]
    #[bench::alternating(args = (10usize), setup = setup_native_630f614c6adf2236)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_630f614c6adf2236)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_630f614c6adf2236)]
    fn native_630f614c6adf2236(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_630f614c6adf2236"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_630f614c6adf2236(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_630F614C6ADF2236,
        GROUP_NAME,
        "count_rust_quarkpc_d_d_d_630f614c6adf2236"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_630f614c6adf2236)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_630f614c6adf2236)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_630f614c6adf2236)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_630f614c6adf2236)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_630f614c6adf2236)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_630f614c6adf2236)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_630f614c6adf2236)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_630f614c6adf2236)]
    #[bench::space_run(args = (8usize), setup = setup_rust_630f614c6adf2236)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_630f614c6adf2236)]
    #[bench::alternating(args = (10usize), setup = setup_rust_630f614c6adf2236)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_630f614c6adf2236)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_630f614c6adf2236)]
    fn rust_630f614c6adf2236(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_630f614c6adf2236"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_630f614c6adf2236(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_630F614C6ADF2236,
        GROUP_NAME,
        "count_rust_quarkpc_d_d_d_630f614c6adf2236"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_630f614c6adf2236)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_630f614c6adf2236)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_630f614c6adf2236)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_630f614c6adf2236)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_630f614c6adf2236)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_630f614c6adf2236)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_630f614c6adf2236)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_630f614c6adf2236)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_630f614c6adf2236)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_630f614c6adf2236)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_630f614c6adf2236)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_630f614c6adf2236)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_630f614c6adf2236)]
    fn reference_630f614c6adf2236(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_630f614c6adf2236"
        );
        std::hint::black_box(result)
    }
    fn setup_native_675378c6cec2874f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_675378C6CEC2874F,
        GROUP_NAME,
        "count_pcre_miuibrowser_d_d_d_675378c6cec2874f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_675378c6cec2874f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_675378c6cec2874f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_675378c6cec2874f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_675378c6cec2874f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_675378c6cec2874f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_675378c6cec2874f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_675378c6cec2874f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_675378c6cec2874f)]
    #[bench::space_run(args = (8usize), setup = setup_native_675378c6cec2874f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_675378c6cec2874f)]
    #[bench::alternating(args = (10usize), setup = setup_native_675378c6cec2874f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_675378c6cec2874f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_675378c6cec2874f)]
    fn native_675378c6cec2874f(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_675378c6cec2874f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_675378c6cec2874f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_675378C6CEC2874F,
        GROUP_NAME,
        "count_rust_miuibrowser_d_d_d_675378c6cec2874f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_675378c6cec2874f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_675378c6cec2874f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_675378c6cec2874f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_675378c6cec2874f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_675378c6cec2874f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_675378c6cec2874f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_675378c6cec2874f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_675378c6cec2874f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_675378c6cec2874f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_675378c6cec2874f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_675378c6cec2874f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_675378c6cec2874f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_675378c6cec2874f)]
    fn rust_675378c6cec2874f(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_675378c6cec2874f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_675378c6cec2874f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_675378C6CEC2874F,
        GROUP_NAME,
        "count_rust_miuibrowser_d_d_d_675378c6cec2874f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_675378c6cec2874f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_675378c6cec2874f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_675378c6cec2874f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_675378c6cec2874f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_675378c6cec2874f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_675378c6cec2874f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_675378c6cec2874f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_675378c6cec2874f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_675378c6cec2874f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_675378c6cec2874f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_675378c6cec2874f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_675378c6cec2874f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_675378c6cec2874f)]
    fn reference_675378c6cec2874f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_675378c6cec2874f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6c1573a30bcc9571(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6C1573A30BCC9571,
        GROUP_NAME,
        "count_pcre_mint_browser_d_d_6c1573a30bcc9571"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6c1573a30bcc9571)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6c1573a30bcc9571)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6c1573a30bcc9571)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6c1573a30bcc9571)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6c1573a30bcc9571)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6c1573a30bcc9571)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6c1573a30bcc9571)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6c1573a30bcc9571)]
    #[bench::space_run(args = (8usize), setup = setup_native_6c1573a30bcc9571)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6c1573a30bcc9571)]
    #[bench::alternating(args = (10usize), setup = setup_native_6c1573a30bcc9571)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6c1573a30bcc9571)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6c1573a30bcc9571)]
    fn native_6c1573a30bcc9571(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6c1573a30bcc9571"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6c1573a30bcc9571(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6C1573A30BCC9571,
        GROUP_NAME,
        "count_rust_mint_browser_d_d_6c1573a30bcc9571"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6c1573a30bcc9571)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6c1573a30bcc9571)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6c1573a30bcc9571)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6c1573a30bcc9571)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6c1573a30bcc9571)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6c1573a30bcc9571)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6c1573a30bcc9571)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6c1573a30bcc9571)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6c1573a30bcc9571)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6c1573a30bcc9571)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6c1573a30bcc9571)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6c1573a30bcc9571)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6c1573a30bcc9571)]
    fn rust_6c1573a30bcc9571(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6c1573a30bcc9571"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6c1573a30bcc9571(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6C1573A30BCC9571,
        GROUP_NAME,
        "count_rust_mint_browser_d_d_6c1573a30bcc9571"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6c1573a30bcc9571)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6c1573a30bcc9571)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6c1573a30bcc9571)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6c1573a30bcc9571)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6c1573a30bcc9571)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6c1573a30bcc9571)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6c1573a30bcc9571)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6c1573a30bcc9571)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6c1573a30bcc9571)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6c1573a30bcc9571)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6c1573a30bcc9571)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6c1573a30bcc9571)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6c1573a30bcc9571)]
    fn reference_6c1573a30bcc9571(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6c1573a30bcc9571"
        );
        std::hint::black_box(result)
    }
    fn setup_native_724de43c676a5bbc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_724DE43C676A5BBC,
        GROUP_NAME,
        "count_pcre_whale_d_d_d_724de43c676a5bbc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_724de43c676a5bbc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_724de43c676a5bbc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_724de43c676a5bbc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_724de43c676a5bbc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_724de43c676a5bbc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_724de43c676a5bbc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_724de43c676a5bbc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_724de43c676a5bbc)]
    #[bench::space_run(args = (8usize), setup = setup_native_724de43c676a5bbc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_724de43c676a5bbc)]
    #[bench::alternating(args = (10usize), setup = setup_native_724de43c676a5bbc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_724de43c676a5bbc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_724de43c676a5bbc)]
    fn native_724de43c676a5bbc(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_724de43c676a5bbc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_724de43c676a5bbc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_724DE43C676A5BBC,
        GROUP_NAME,
        "count_rust_whale_d_d_d_724de43c676a5bbc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_724de43c676a5bbc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_724de43c676a5bbc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_724de43c676a5bbc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_724de43c676a5bbc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_724de43c676a5bbc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_724de43c676a5bbc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_724de43c676a5bbc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_724de43c676a5bbc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_724de43c676a5bbc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_724de43c676a5bbc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_724de43c676a5bbc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_724de43c676a5bbc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_724de43c676a5bbc)]
    fn rust_724de43c676a5bbc(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_724de43c676a5bbc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_724de43c676a5bbc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_724DE43C676A5BBC,
        GROUP_NAME,
        "count_rust_whale_d_d_d_724de43c676a5bbc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_724de43c676a5bbc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_724de43c676a5bbc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_724de43c676a5bbc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_724de43c676a5bbc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_724de43c676a5bbc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_724de43c676a5bbc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_724de43c676a5bbc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_724de43c676a5bbc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_724de43c676a5bbc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_724de43c676a5bbc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_724de43c676a5bbc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_724de43c676a5bbc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_724de43c676a5bbc)]
    fn reference_724de43c676a5bbc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_724de43c676a5bbc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7a1d8ae3cf704795(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7A1D8AE3CF704795,
        GROUP_NAME,
        "count_pcre_kurio_d_d_d_7a1d8ae3cf704795"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7a1d8ae3cf704795)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7a1d8ae3cf704795)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7a1d8ae3cf704795)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7a1d8ae3cf704795)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7a1d8ae3cf704795)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7a1d8ae3cf704795)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7a1d8ae3cf704795)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7a1d8ae3cf704795)]
    #[bench::space_run(args = (8usize), setup = setup_native_7a1d8ae3cf704795)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7a1d8ae3cf704795)]
    #[bench::alternating(args = (10usize), setup = setup_native_7a1d8ae3cf704795)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7a1d8ae3cf704795)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7a1d8ae3cf704795)]
    fn native_7a1d8ae3cf704795(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7a1d8ae3cf704795"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7a1d8ae3cf704795(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7A1D8AE3CF704795,
        GROUP_NAME,
        "count_rust_kurio_d_d_d_7a1d8ae3cf704795"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7a1d8ae3cf704795)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7a1d8ae3cf704795)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7a1d8ae3cf704795)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7a1d8ae3cf704795)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7a1d8ae3cf704795)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7a1d8ae3cf704795)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7a1d8ae3cf704795)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7a1d8ae3cf704795)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7a1d8ae3cf704795)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7a1d8ae3cf704795)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7a1d8ae3cf704795)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7a1d8ae3cf704795)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7a1d8ae3cf704795)]
    fn rust_7a1d8ae3cf704795(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7a1d8ae3cf704795"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a1d8ae3cf704795(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A1D8AE3CF704795,
        GROUP_NAME,
        "count_rust_kurio_d_d_d_7a1d8ae3cf704795"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a1d8ae3cf704795)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a1d8ae3cf704795)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a1d8ae3cf704795)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a1d8ae3cf704795)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a1d8ae3cf704795)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a1d8ae3cf704795)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a1d8ae3cf704795)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a1d8ae3cf704795)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a1d8ae3cf704795)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a1d8ae3cf704795)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a1d8ae3cf704795)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a1d8ae3cf704795)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a1d8ae3cf704795)]
    fn reference_7a1d8ae3cf704795(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a1d8ae3cf704795"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7c0d23154bd50589(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7C0D23154BD50589,
        GROUP_NAME,
        "count_pcre_pingdomtms_d_d_d_7c0d23154bd50589"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7c0d23154bd50589)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7c0d23154bd50589)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7c0d23154bd50589)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7c0d23154bd50589)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7c0d23154bd50589)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7c0d23154bd50589)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7c0d23154bd50589)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7c0d23154bd50589)]
    #[bench::space_run(args = (8usize), setup = setup_native_7c0d23154bd50589)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7c0d23154bd50589)]
    #[bench::alternating(args = (10usize), setup = setup_native_7c0d23154bd50589)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7c0d23154bd50589)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7c0d23154bd50589)]
    fn native_7c0d23154bd50589(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7c0d23154bd50589"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7c0d23154bd50589(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7C0D23154BD50589,
        GROUP_NAME,
        "count_rust_pingdomtms_d_d_d_7c0d23154bd50589"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7c0d23154bd50589)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7c0d23154bd50589)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7c0d23154bd50589)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7c0d23154bd50589)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7c0d23154bd50589)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7c0d23154bd50589)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7c0d23154bd50589)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7c0d23154bd50589)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7c0d23154bd50589)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7c0d23154bd50589)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7c0d23154bd50589)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7c0d23154bd50589)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7c0d23154bd50589)]
    fn rust_7c0d23154bd50589(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7c0d23154bd50589"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7c0d23154bd50589(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7C0D23154BD50589,
        GROUP_NAME,
        "count_rust_pingdomtms_d_d_d_7c0d23154bd50589"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7c0d23154bd50589)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7c0d23154bd50589)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7c0d23154bd50589)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7c0d23154bd50589)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7c0d23154bd50589)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7c0d23154bd50589)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7c0d23154bd50589)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7c0d23154bd50589)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7c0d23154bd50589)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7c0d23154bd50589)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7c0d23154bd50589)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7c0d23154bd50589)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7c0d23154bd50589)]
    fn reference_7c0d23154bd50589(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7c0d23154bd50589"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7eb5819b7bdc4bf9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7EB5819B7BDC4BF9,
        GROUP_NAME,
        "count_pcre_adg_d_d_d_7eb5819b7bdc4bf9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7eb5819b7bdc4bf9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7eb5819b7bdc4bf9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7eb5819b7bdc4bf9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7eb5819b7bdc4bf9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7eb5819b7bdc4bf9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7eb5819b7bdc4bf9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7eb5819b7bdc4bf9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7eb5819b7bdc4bf9)]
    #[bench::space_run(args = (8usize), setup = setup_native_7eb5819b7bdc4bf9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7eb5819b7bdc4bf9)]
    #[bench::alternating(args = (10usize), setup = setup_native_7eb5819b7bdc4bf9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7eb5819b7bdc4bf9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7eb5819b7bdc4bf9)]
    fn native_7eb5819b7bdc4bf9(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7eb5819b7bdc4bf9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7eb5819b7bdc4bf9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7EB5819B7BDC4BF9,
        GROUP_NAME,
        "count_rust_adg_d_d_d_7eb5819b7bdc4bf9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7eb5819b7bdc4bf9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7eb5819b7bdc4bf9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7eb5819b7bdc4bf9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7eb5819b7bdc4bf9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7eb5819b7bdc4bf9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7eb5819b7bdc4bf9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7eb5819b7bdc4bf9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7eb5819b7bdc4bf9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7eb5819b7bdc4bf9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7eb5819b7bdc4bf9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7eb5819b7bdc4bf9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7eb5819b7bdc4bf9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7eb5819b7bdc4bf9)]
    fn rust_7eb5819b7bdc4bf9(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7eb5819b7bdc4bf9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7eb5819b7bdc4bf9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7EB5819B7BDC4BF9,
        GROUP_NAME,
        "count_rust_adg_d_d_d_7eb5819b7bdc4bf9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7eb5819b7bdc4bf9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7eb5819b7bdc4bf9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7eb5819b7bdc4bf9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7eb5819b7bdc4bf9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7eb5819b7bdc4bf9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7eb5819b7bdc4bf9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7eb5819b7bdc4bf9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7eb5819b7bdc4bf9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7eb5819b7bdc4bf9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7eb5819b7bdc4bf9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7eb5819b7bdc4bf9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7eb5819b7bdc4bf9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7eb5819b7bdc4bf9)]
    fn reference_7eb5819b7bdc4bf9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7eb5819b7bdc4bf9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8c5784af38b47ed5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8C5784AF38B47ED5,
        GROUP_NAME,
        "count_pcre_atcontent_d_d_d_8c5784af38b47ed5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8c5784af38b47ed5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8c5784af38b47ed5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8c5784af38b47ed5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8c5784af38b47ed5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8c5784af38b47ed5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8c5784af38b47ed5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8c5784af38b47ed5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8c5784af38b47ed5)]
    #[bench::space_run(args = (8usize), setup = setup_native_8c5784af38b47ed5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8c5784af38b47ed5)]
    #[bench::alternating(args = (10usize), setup = setup_native_8c5784af38b47ed5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8c5784af38b47ed5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8c5784af38b47ed5)]
    fn native_8c5784af38b47ed5(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8c5784af38b47ed5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8c5784af38b47ed5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8C5784AF38B47ED5,
        GROUP_NAME,
        "count_rust_atcontent_d_d_d_8c5784af38b47ed5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8c5784af38b47ed5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8c5784af38b47ed5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8c5784af38b47ed5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8c5784af38b47ed5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8c5784af38b47ed5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8c5784af38b47ed5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8c5784af38b47ed5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8c5784af38b47ed5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8c5784af38b47ed5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8c5784af38b47ed5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8c5784af38b47ed5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8c5784af38b47ed5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8c5784af38b47ed5)]
    fn rust_8c5784af38b47ed5(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8c5784af38b47ed5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8c5784af38b47ed5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8C5784AF38B47ED5,
        GROUP_NAME,
        "count_rust_atcontent_d_d_d_8c5784af38b47ed5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8c5784af38b47ed5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8c5784af38b47ed5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8c5784af38b47ed5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8c5784af38b47ed5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8c5784af38b47ed5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8c5784af38b47ed5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8c5784af38b47ed5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8c5784af38b47ed5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8c5784af38b47ed5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8c5784af38b47ed5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8c5784af38b47ed5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8c5784af38b47ed5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8c5784af38b47ed5)]
    fn reference_8c5784af38b47ed5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8c5784af38b47ed5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8d8dff32061dc476(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8D8DFF32061DC476,
        GROUP_NAME,
        "count_pcre_comodo_dragon_d_d_8d8dff32061dc476"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8d8dff32061dc476)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8d8dff32061dc476)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8d8dff32061dc476)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8d8dff32061dc476)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8d8dff32061dc476)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8d8dff32061dc476)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8d8dff32061dc476)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8d8dff32061dc476)]
    #[bench::space_run(args = (8usize), setup = setup_native_8d8dff32061dc476)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8d8dff32061dc476)]
    #[bench::alternating(args = (10usize), setup = setup_native_8d8dff32061dc476)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8d8dff32061dc476)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8d8dff32061dc476)]
    fn native_8d8dff32061dc476(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8d8dff32061dc476"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8d8dff32061dc476(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8D8DFF32061DC476,
        GROUP_NAME,
        "count_rust_comodo_dragon_d_d_8d8dff32061dc476"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8d8dff32061dc476)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8d8dff32061dc476)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8d8dff32061dc476)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8d8dff32061dc476)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8d8dff32061dc476)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8d8dff32061dc476)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8d8dff32061dc476)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8d8dff32061dc476)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8d8dff32061dc476)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8d8dff32061dc476)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8d8dff32061dc476)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8d8dff32061dc476)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8d8dff32061dc476)]
    fn rust_8d8dff32061dc476(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8d8dff32061dc476"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8d8dff32061dc476(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8D8DFF32061DC476,
        GROUP_NAME,
        "count_rust_comodo_dragon_d_d_8d8dff32061dc476"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8d8dff32061dc476)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8d8dff32061dc476)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8d8dff32061dc476)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8d8dff32061dc476)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8d8dff32061dc476)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8d8dff32061dc476)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8d8dff32061dc476)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8d8dff32061dc476)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8d8dff32061dc476)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8d8dff32061dc476)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8d8dff32061dc476)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8d8dff32061dc476)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8d8dff32061dc476)]
    fn reference_8d8dff32061dc476(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8d8dff32061dc476"
        );
        std::hint::black_box(result)
    }
    fn setup_native_948d830e01881bec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_948D830E01881BEC,
        GROUP_NAME,
        "count_pcre_agency_d_d_d_948d830e01881bec"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_948d830e01881bec)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_948d830e01881bec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_948d830e01881bec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_948d830e01881bec)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_948d830e01881bec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_948d830e01881bec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_948d830e01881bec)]
    #[bench::zero_run(args = (7usize), setup = setup_native_948d830e01881bec)]
    #[bench::space_run(args = (8usize), setup = setup_native_948d830e01881bec)]
    #[bench::newline_run(args = (9usize), setup = setup_native_948d830e01881bec)]
    #[bench::alternating(args = (10usize), setup = setup_native_948d830e01881bec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_948d830e01881bec)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_948d830e01881bec)]
    fn native_948d830e01881bec(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_948d830e01881bec"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_948d830e01881bec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_948D830E01881BEC,
        GROUP_NAME,
        "count_rust_agency_d_d_d_948d830e01881bec"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_948d830e01881bec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_948d830e01881bec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_948d830e01881bec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_948d830e01881bec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_948d830e01881bec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_948d830e01881bec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_948d830e01881bec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_948d830e01881bec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_948d830e01881bec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_948d830e01881bec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_948d830e01881bec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_948d830e01881bec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_948d830e01881bec)]
    fn rust_948d830e01881bec(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_948d830e01881bec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_948d830e01881bec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_948D830E01881BEC,
        GROUP_NAME,
        "count_rust_agency_d_d_d_948d830e01881bec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_948d830e01881bec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_948d830e01881bec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_948d830e01881bec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_948d830e01881bec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_948d830e01881bec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_948d830e01881bec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_948d830e01881bec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_948d830e01881bec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_948d830e01881bec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_948d830e01881bec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_948d830e01881bec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_948d830e01881bec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_948d830e01881bec)]
    fn reference_948d830e01881bec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_948d830e01881bec"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9926bdc5bbb04d11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9926BDC5BBB04D11,
        GROUP_NAME,
        "count_pcre_phantomjs_d_d_d_9926bdc5bbb04d11"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9926bdc5bbb04d11)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9926bdc5bbb04d11)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9926bdc5bbb04d11)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9926bdc5bbb04d11)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9926bdc5bbb04d11)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9926bdc5bbb04d11)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9926bdc5bbb04d11)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9926bdc5bbb04d11)]
    #[bench::space_run(args = (8usize), setup = setup_native_9926bdc5bbb04d11)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9926bdc5bbb04d11)]
    #[bench::alternating(args = (10usize), setup = setup_native_9926bdc5bbb04d11)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9926bdc5bbb04d11)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9926bdc5bbb04d11)]
    fn native_9926bdc5bbb04d11(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9926bdc5bbb04d11"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9926bdc5bbb04d11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9926BDC5BBB04D11,
        GROUP_NAME,
        "count_rust_phantomjs_d_d_d_9926bdc5bbb04d11"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9926bdc5bbb04d11)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9926bdc5bbb04d11)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9926bdc5bbb04d11)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9926bdc5bbb04d11)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9926bdc5bbb04d11)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9926bdc5bbb04d11)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9926bdc5bbb04d11)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9926bdc5bbb04d11)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9926bdc5bbb04d11)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9926bdc5bbb04d11)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9926bdc5bbb04d11)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9926bdc5bbb04d11)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9926bdc5bbb04d11)]
    fn rust_9926bdc5bbb04d11(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9926bdc5bbb04d11"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9926bdc5bbb04d11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9926BDC5BBB04D11,
        GROUP_NAME,
        "count_rust_phantomjs_d_d_d_9926bdc5bbb04d11"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9926bdc5bbb04d11)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9926bdc5bbb04d11)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9926bdc5bbb04d11)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9926bdc5bbb04d11)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9926bdc5bbb04d11)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9926bdc5bbb04d11)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9926bdc5bbb04d11)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9926bdc5bbb04d11)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9926bdc5bbb04d11)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9926bdc5bbb04d11)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9926bdc5bbb04d11)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9926bdc5bbb04d11)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9926bdc5bbb04d11)]
    fn reference_9926bdc5bbb04d11(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9926bdc5bbb04d11"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9cdcbb7402479aec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9CDCBB7402479AEC,
        GROUP_NAME,
        "count_pcre_pyamf_d_d_d_9cdcbb7402479aec"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9cdcbb7402479aec)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9cdcbb7402479aec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9cdcbb7402479aec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9cdcbb7402479aec)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9cdcbb7402479aec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9cdcbb7402479aec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9cdcbb7402479aec)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9cdcbb7402479aec)]
    #[bench::space_run(args = (8usize), setup = setup_native_9cdcbb7402479aec)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9cdcbb7402479aec)]
    #[bench::alternating(args = (10usize), setup = setup_native_9cdcbb7402479aec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9cdcbb7402479aec)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9cdcbb7402479aec)]
    fn native_9cdcbb7402479aec(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9cdcbb7402479aec"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9cdcbb7402479aec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9CDCBB7402479AEC,
        GROUP_NAME,
        "count_rust_pyamf_d_d_d_9cdcbb7402479aec"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9cdcbb7402479aec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9cdcbb7402479aec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9cdcbb7402479aec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9cdcbb7402479aec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9cdcbb7402479aec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9cdcbb7402479aec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9cdcbb7402479aec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9cdcbb7402479aec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9cdcbb7402479aec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9cdcbb7402479aec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9cdcbb7402479aec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9cdcbb7402479aec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9cdcbb7402479aec)]
    fn rust_9cdcbb7402479aec(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9cdcbb7402479aec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9cdcbb7402479aec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9CDCBB7402479AEC,
        GROUP_NAME,
        "count_rust_pyamf_d_d_d_9cdcbb7402479aec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9cdcbb7402479aec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9cdcbb7402479aec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9cdcbb7402479aec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9cdcbb7402479aec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9cdcbb7402479aec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9cdcbb7402479aec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9cdcbb7402479aec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9cdcbb7402479aec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9cdcbb7402479aec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9cdcbb7402479aec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9cdcbb7402479aec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9cdcbb7402479aec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9cdcbb7402479aec)]
    fn reference_9cdcbb7402479aec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9cdcbb7402479aec"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9e8dcbdec2401385(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9E8DCBDEC2401385,
        GROUP_NAME,
        "count_pcre_yabrowser_d_d_d_9e8dcbdec2401385"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9e8dcbdec2401385)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9e8dcbdec2401385)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9e8dcbdec2401385)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9e8dcbdec2401385)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9e8dcbdec2401385)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9e8dcbdec2401385)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9e8dcbdec2401385)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9e8dcbdec2401385)]
    #[bench::space_run(args = (8usize), setup = setup_native_9e8dcbdec2401385)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9e8dcbdec2401385)]
    #[bench::alternating(args = (10usize), setup = setup_native_9e8dcbdec2401385)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9e8dcbdec2401385)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9e8dcbdec2401385)]
    fn native_9e8dcbdec2401385(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9e8dcbdec2401385"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9e8dcbdec2401385(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9E8DCBDEC2401385,
        GROUP_NAME,
        "count_rust_yabrowser_d_d_d_9e8dcbdec2401385"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9e8dcbdec2401385)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9e8dcbdec2401385)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9e8dcbdec2401385)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9e8dcbdec2401385)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9e8dcbdec2401385)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9e8dcbdec2401385)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9e8dcbdec2401385)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9e8dcbdec2401385)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9e8dcbdec2401385)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9e8dcbdec2401385)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9e8dcbdec2401385)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9e8dcbdec2401385)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9e8dcbdec2401385)]
    fn rust_9e8dcbdec2401385(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9e8dcbdec2401385"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9e8dcbdec2401385(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9E8DCBDEC2401385,
        GROUP_NAME,
        "count_rust_yabrowser_d_d_d_9e8dcbdec2401385"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9e8dcbdec2401385)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9e8dcbdec2401385)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9e8dcbdec2401385)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9e8dcbdec2401385)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9e8dcbdec2401385)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9e8dcbdec2401385)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9e8dcbdec2401385)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9e8dcbdec2401385)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9e8dcbdec2401385)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9e8dcbdec2401385)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9e8dcbdec2401385)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9e8dcbdec2401385)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9e8dcbdec2401385)]
    fn reference_9e8dcbdec2401385(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9e8dcbdec2401385"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a255338376288f06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A255338376288F06,
        GROUP_NAME,
        "count_pcre_rim_tablet_os_d_a255338376288f06"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a255338376288f06)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a255338376288f06)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a255338376288f06)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a255338376288f06)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a255338376288f06)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a255338376288f06)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a255338376288f06)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a255338376288f06)]
    #[bench::space_run(args = (8usize), setup = setup_native_a255338376288f06)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a255338376288f06)]
    #[bench::alternating(args = (10usize), setup = setup_native_a255338376288f06)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a255338376288f06)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a255338376288f06)]
    fn native_a255338376288f06(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a255338376288f06"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a255338376288f06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A255338376288F06,
        GROUP_NAME,
        "count_rust_rim_tablet_os_d_a255338376288f06"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a255338376288f06)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a255338376288f06)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a255338376288f06)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a255338376288f06)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a255338376288f06)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a255338376288f06)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a255338376288f06)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a255338376288f06)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a255338376288f06)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a255338376288f06)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a255338376288f06)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a255338376288f06)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a255338376288f06)]
    fn rust_a255338376288f06(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a255338376288f06"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a255338376288f06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A255338376288F06,
        GROUP_NAME,
        "count_rust_rim_tablet_os_d_a255338376288f06"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a255338376288f06)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a255338376288f06)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a255338376288f06)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a255338376288f06)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a255338376288f06)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a255338376288f06)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a255338376288f06)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a255338376288f06)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a255338376288f06)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a255338376288f06)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a255338376288f06)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a255338376288f06)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a255338376288f06)]
    fn reference_a255338376288f06(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a255338376288f06"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a57e7b95496eac49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A57E7B95496EAC49,
        GROUP_NAME,
        "count_pcre_musical_ly_app_version_a57e7b95496eac49"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a57e7b95496eac49)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a57e7b95496eac49)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a57e7b95496eac49)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a57e7b95496eac49)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a57e7b95496eac49)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a57e7b95496eac49)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a57e7b95496eac49)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a57e7b95496eac49)]
    #[bench::space_run(args = (8usize), setup = setup_native_a57e7b95496eac49)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a57e7b95496eac49)]
    #[bench::alternating(args = (10usize), setup = setup_native_a57e7b95496eac49)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a57e7b95496eac49)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a57e7b95496eac49)]
    fn native_a57e7b95496eac49(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a57e7b95496eac49"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a57e7b95496eac49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A57E7B95496EAC49,
        GROUP_NAME,
        "count_rust_musical_ly_app_version_a57e7b95496eac49"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a57e7b95496eac49)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a57e7b95496eac49)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a57e7b95496eac49)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a57e7b95496eac49)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a57e7b95496eac49)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a57e7b95496eac49)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a57e7b95496eac49)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a57e7b95496eac49)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a57e7b95496eac49)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a57e7b95496eac49)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a57e7b95496eac49)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a57e7b95496eac49)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a57e7b95496eac49)]
    fn rust_a57e7b95496eac49(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a57e7b95496eac49"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a57e7b95496eac49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A57E7B95496EAC49,
        GROUP_NAME,
        "count_rust_musical_ly_app_version_a57e7b95496eac49"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a57e7b95496eac49)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a57e7b95496eac49)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a57e7b95496eac49)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a57e7b95496eac49)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a57e7b95496eac49)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a57e7b95496eac49)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a57e7b95496eac49)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a57e7b95496eac49)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a57e7b95496eac49)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a57e7b95496eac49)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a57e7b95496eac49)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a57e7b95496eac49)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a57e7b95496eac49)]
    fn reference_a57e7b95496eac49(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a57e7b95496eac49"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a61e6bd16b3626d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A61E6BD16B3626D1,
        GROUP_NAME,
        "count_pcre_arcgis_workforce_d_d_a61e6bd16b3626d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a61e6bd16b3626d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a61e6bd16b3626d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a61e6bd16b3626d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a61e6bd16b3626d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a61e6bd16b3626d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a61e6bd16b3626d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a61e6bd16b3626d1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a61e6bd16b3626d1)]
    #[bench::space_run(args = (8usize), setup = setup_native_a61e6bd16b3626d1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a61e6bd16b3626d1)]
    #[bench::alternating(args = (10usize), setup = setup_native_a61e6bd16b3626d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a61e6bd16b3626d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a61e6bd16b3626d1)]
    fn native_a61e6bd16b3626d1(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a61e6bd16b3626d1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a61e6bd16b3626d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A61E6BD16B3626D1,
        GROUP_NAME,
        "count_rust_arcgis_workforce_d_d_a61e6bd16b3626d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a61e6bd16b3626d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a61e6bd16b3626d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a61e6bd16b3626d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a61e6bd16b3626d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a61e6bd16b3626d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a61e6bd16b3626d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a61e6bd16b3626d1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a61e6bd16b3626d1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a61e6bd16b3626d1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a61e6bd16b3626d1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a61e6bd16b3626d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a61e6bd16b3626d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a61e6bd16b3626d1)]
    fn rust_a61e6bd16b3626d1(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a61e6bd16b3626d1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a61e6bd16b3626d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A61E6BD16B3626D1,
        GROUP_NAME,
        "count_rust_arcgis_workforce_d_d_a61e6bd16b3626d1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a61e6bd16b3626d1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a61e6bd16b3626d1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a61e6bd16b3626d1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a61e6bd16b3626d1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a61e6bd16b3626d1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a61e6bd16b3626d1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a61e6bd16b3626d1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a61e6bd16b3626d1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a61e6bd16b3626d1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a61e6bd16b3626d1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a61e6bd16b3626d1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a61e6bd16b3626d1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a61e6bd16b3626d1)]
    fn reference_a61e6bd16b3626d1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a61e6bd16b3626d1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bee8b3da2493926d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BEE8B3DA2493926D,
        GROUP_NAME,
        "count_pcre_quark_d_d_d_bee8b3da2493926d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bee8b3da2493926d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bee8b3da2493926d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bee8b3da2493926d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bee8b3da2493926d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bee8b3da2493926d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bee8b3da2493926d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bee8b3da2493926d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bee8b3da2493926d)]
    #[bench::space_run(args = (8usize), setup = setup_native_bee8b3da2493926d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bee8b3da2493926d)]
    #[bench::alternating(args = (10usize), setup = setup_native_bee8b3da2493926d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bee8b3da2493926d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bee8b3da2493926d)]
    fn native_bee8b3da2493926d(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bee8b3da2493926d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bee8b3da2493926d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BEE8B3DA2493926D,
        GROUP_NAME,
        "count_rust_quark_d_d_d_bee8b3da2493926d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bee8b3da2493926d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bee8b3da2493926d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bee8b3da2493926d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bee8b3da2493926d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bee8b3da2493926d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bee8b3da2493926d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bee8b3da2493926d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bee8b3da2493926d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bee8b3da2493926d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bee8b3da2493926d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bee8b3da2493926d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bee8b3da2493926d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bee8b3da2493926d)]
    fn rust_bee8b3da2493926d(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bee8b3da2493926d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bee8b3da2493926d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BEE8B3DA2493926D,
        GROUP_NAME,
        "count_rust_quark_d_d_d_bee8b3da2493926d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bee8b3da2493926d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bee8b3da2493926d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bee8b3da2493926d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bee8b3da2493926d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bee8b3da2493926d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bee8b3da2493926d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bee8b3da2493926d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bee8b3da2493926d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bee8b3da2493926d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bee8b3da2493926d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bee8b3da2493926d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bee8b3da2493926d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bee8b3da2493926d)]
    fn reference_bee8b3da2493926d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bee8b3da2493926d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bf9c18122860d206(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BF9C18122860D206,
        GROUP_NAME,
        "count_pcre_qtwebengine_d_d_d_bf9c18122860d206"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bf9c18122860d206)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bf9c18122860d206)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bf9c18122860d206)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bf9c18122860d206)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bf9c18122860d206)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bf9c18122860d206)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bf9c18122860d206)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bf9c18122860d206)]
    #[bench::space_run(args = (8usize), setup = setup_native_bf9c18122860d206)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bf9c18122860d206)]
    #[bench::alternating(args = (10usize), setup = setup_native_bf9c18122860d206)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bf9c18122860d206)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bf9c18122860d206)]
    fn native_bf9c18122860d206(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bf9c18122860d206"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bf9c18122860d206(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BF9C18122860D206,
        GROUP_NAME,
        "count_rust_qtwebengine_d_d_d_bf9c18122860d206"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bf9c18122860d206)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bf9c18122860d206)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bf9c18122860d206)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bf9c18122860d206)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bf9c18122860d206)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bf9c18122860d206)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bf9c18122860d206)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bf9c18122860d206)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bf9c18122860d206)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bf9c18122860d206)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bf9c18122860d206)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bf9c18122860d206)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bf9c18122860d206)]
    fn rust_bf9c18122860d206(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bf9c18122860d206"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bf9c18122860d206(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BF9C18122860D206,
        GROUP_NAME,
        "count_rust_qtwebengine_d_d_d_bf9c18122860d206"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bf9c18122860d206)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bf9c18122860d206)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bf9c18122860d206)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bf9c18122860d206)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bf9c18122860d206)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bf9c18122860d206)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bf9c18122860d206)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bf9c18122860d206)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bf9c18122860d206)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bf9c18122860d206)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bf9c18122860d206)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bf9c18122860d206)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bf9c18122860d206)]
    fn reference_bf9c18122860d206(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bf9c18122860d206"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bfed885ce4762af9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BFED885CE4762AF9,
        GROUP_NAME,
        "count_pcre_transmit_d_d_d_bfed885ce4762af9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bfed885ce4762af9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bfed885ce4762af9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bfed885ce4762af9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bfed885ce4762af9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bfed885ce4762af9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bfed885ce4762af9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bfed885ce4762af9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bfed885ce4762af9)]
    #[bench::space_run(args = (8usize), setup = setup_native_bfed885ce4762af9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bfed885ce4762af9)]
    #[bench::alternating(args = (10usize), setup = setup_native_bfed885ce4762af9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bfed885ce4762af9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bfed885ce4762af9)]
    fn native_bfed885ce4762af9(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bfed885ce4762af9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bfed885ce4762af9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BFED885CE4762AF9,
        GROUP_NAME,
        "count_rust_transmit_d_d_d_bfed885ce4762af9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bfed885ce4762af9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bfed885ce4762af9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bfed885ce4762af9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bfed885ce4762af9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bfed885ce4762af9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bfed885ce4762af9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bfed885ce4762af9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bfed885ce4762af9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bfed885ce4762af9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bfed885ce4762af9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bfed885ce4762af9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bfed885ce4762af9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bfed885ce4762af9)]
    fn rust_bfed885ce4762af9(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bfed885ce4762af9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bfed885ce4762af9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BFED885CE4762AF9,
        GROUP_NAME,
        "count_rust_transmit_d_d_d_bfed885ce4762af9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bfed885ce4762af9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bfed885ce4762af9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bfed885ce4762af9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bfed885ce4762af9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bfed885ce4762af9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bfed885ce4762af9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bfed885ce4762af9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bfed885ce4762af9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bfed885ce4762af9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bfed885ce4762af9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bfed885ce4762af9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bfed885ce4762af9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bfed885ce4762af9)]
    fn reference_bfed885ce4762af9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bfed885ce4762af9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c5b96024b10949b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C5B96024B10949B5,
        GROUP_NAME,
        "count_pcre_firefox_d_d_basilisk_c5b96024b10949b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c5b96024b10949b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c5b96024b10949b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c5b96024b10949b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c5b96024b10949b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c5b96024b10949b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c5b96024b10949b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c5b96024b10949b5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c5b96024b10949b5)]
    #[bench::space_run(args = (8usize), setup = setup_native_c5b96024b10949b5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c5b96024b10949b5)]
    #[bench::alternating(args = (10usize), setup = setup_native_c5b96024b10949b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c5b96024b10949b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c5b96024b10949b5)]
    fn native_c5b96024b10949b5(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c5b96024b10949b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c5b96024b10949b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C5B96024B10949B5,
        GROUP_NAME,
        "count_rust_firefox_d_d_basilisk_c5b96024b10949b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c5b96024b10949b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c5b96024b10949b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c5b96024b10949b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c5b96024b10949b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c5b96024b10949b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c5b96024b10949b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c5b96024b10949b5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c5b96024b10949b5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c5b96024b10949b5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c5b96024b10949b5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c5b96024b10949b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c5b96024b10949b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c5b96024b10949b5)]
    fn rust_c5b96024b10949b5(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c5b96024b10949b5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c5b96024b10949b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C5B96024B10949B5,
        GROUP_NAME,
        "count_rust_firefox_d_d_basilisk_c5b96024b10949b5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c5b96024b10949b5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c5b96024b10949b5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c5b96024b10949b5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c5b96024b10949b5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c5b96024b10949b5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c5b96024b10949b5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c5b96024b10949b5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c5b96024b10949b5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c5b96024b10949b5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c5b96024b10949b5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c5b96024b10949b5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c5b96024b10949b5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c5b96024b10949b5)]
    fn reference_c5b96024b10949b5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c5b96024b10949b5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c64237ecaa11122a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C64237ECAA11122A,
        GROUP_NAME,
        "count_pcre_ghost_d_d_d_c64237ecaa11122a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c64237ecaa11122a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c64237ecaa11122a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c64237ecaa11122a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c64237ecaa11122a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c64237ecaa11122a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c64237ecaa11122a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c64237ecaa11122a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c64237ecaa11122a)]
    #[bench::space_run(args = (8usize), setup = setup_native_c64237ecaa11122a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c64237ecaa11122a)]
    #[bench::alternating(args = (10usize), setup = setup_native_c64237ecaa11122a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c64237ecaa11122a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c64237ecaa11122a)]
    fn native_c64237ecaa11122a(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c64237ecaa11122a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c64237ecaa11122a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C64237ECAA11122A,
        GROUP_NAME,
        "count_rust_ghost_d_d_d_c64237ecaa11122a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c64237ecaa11122a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c64237ecaa11122a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c64237ecaa11122a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c64237ecaa11122a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c64237ecaa11122a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c64237ecaa11122a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c64237ecaa11122a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c64237ecaa11122a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c64237ecaa11122a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c64237ecaa11122a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c64237ecaa11122a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c64237ecaa11122a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c64237ecaa11122a)]
    fn rust_c64237ecaa11122a(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c64237ecaa11122a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c64237ecaa11122a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C64237ECAA11122A,
        GROUP_NAME,
        "count_rust_ghost_d_d_d_c64237ecaa11122a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c64237ecaa11122a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c64237ecaa11122a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c64237ecaa11122a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c64237ecaa11122a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c64237ecaa11122a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c64237ecaa11122a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c64237ecaa11122a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c64237ecaa11122a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c64237ecaa11122a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c64237ecaa11122a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c64237ecaa11122a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c64237ecaa11122a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c64237ecaa11122a)]
    fn reference_c64237ecaa11122a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c64237ecaa11122a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ddfa50a15f2cd2b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DDFA50A15F2CD2B2,
        GROUP_NAME,
        "count_pcre_weibo_d_d_d_ddfa50a15f2cd2b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ddfa50a15f2cd2b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ddfa50a15f2cd2b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ddfa50a15f2cd2b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ddfa50a15f2cd2b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ddfa50a15f2cd2b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ddfa50a15f2cd2b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ddfa50a15f2cd2b2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ddfa50a15f2cd2b2)]
    #[bench::space_run(args = (8usize), setup = setup_native_ddfa50a15f2cd2b2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ddfa50a15f2cd2b2)]
    #[bench::alternating(args = (10usize), setup = setup_native_ddfa50a15f2cd2b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ddfa50a15f2cd2b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ddfa50a15f2cd2b2)]
    fn native_ddfa50a15f2cd2b2(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ddfa50a15f2cd2b2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ddfa50a15f2cd2b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DDFA50A15F2CD2B2,
        GROUP_NAME,
        "count_rust_weibo_d_d_d_ddfa50a15f2cd2b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ddfa50a15f2cd2b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ddfa50a15f2cd2b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ddfa50a15f2cd2b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ddfa50a15f2cd2b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ddfa50a15f2cd2b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ddfa50a15f2cd2b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ddfa50a15f2cd2b2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ddfa50a15f2cd2b2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ddfa50a15f2cd2b2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ddfa50a15f2cd2b2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ddfa50a15f2cd2b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ddfa50a15f2cd2b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ddfa50a15f2cd2b2)]
    fn rust_ddfa50a15f2cd2b2(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ddfa50a15f2cd2b2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ddfa50a15f2cd2b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DDFA50A15F2CD2B2,
        GROUP_NAME,
        "count_rust_weibo_d_d_d_ddfa50a15f2cd2b2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ddfa50a15f2cd2b2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ddfa50a15f2cd2b2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ddfa50a15f2cd2b2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ddfa50a15f2cd2b2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ddfa50a15f2cd2b2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ddfa50a15f2cd2b2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ddfa50a15f2cd2b2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ddfa50a15f2cd2b2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ddfa50a15f2cd2b2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ddfa50a15f2cd2b2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ddfa50a15f2cd2b2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ddfa50a15f2cd2b2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ddfa50a15f2cd2b2)]
    fn reference_ddfa50a15f2cd2b2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ddfa50a15f2cd2b2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e18cb5dea118a176(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E18CB5DEA118A176,
        GROUP_NAME,
        "count_pcre_slack_ssb_d_d_e18cb5dea118a176"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e18cb5dea118a176)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e18cb5dea118a176)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e18cb5dea118a176)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e18cb5dea118a176)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e18cb5dea118a176)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e18cb5dea118a176)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e18cb5dea118a176)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e18cb5dea118a176)]
    #[bench::space_run(args = (8usize), setup = setup_native_e18cb5dea118a176)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e18cb5dea118a176)]
    #[bench::alternating(args = (10usize), setup = setup_native_e18cb5dea118a176)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e18cb5dea118a176)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e18cb5dea118a176)]
    fn native_e18cb5dea118a176(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e18cb5dea118a176"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e18cb5dea118a176(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E18CB5DEA118A176,
        GROUP_NAME,
        "count_rust_slack_ssb_d_d_e18cb5dea118a176"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e18cb5dea118a176)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e18cb5dea118a176)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e18cb5dea118a176)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e18cb5dea118a176)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e18cb5dea118a176)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e18cb5dea118a176)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e18cb5dea118a176)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e18cb5dea118a176)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e18cb5dea118a176)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e18cb5dea118a176)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e18cb5dea118a176)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e18cb5dea118a176)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e18cb5dea118a176)]
    fn rust_e18cb5dea118a176(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e18cb5dea118a176"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e18cb5dea118a176(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E18CB5DEA118A176,
        GROUP_NAME,
        "count_rust_slack_ssb_d_d_e18cb5dea118a176"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e18cb5dea118a176)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e18cb5dea118a176)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e18cb5dea118a176)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e18cb5dea118a176)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e18cb5dea118a176)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e18cb5dea118a176)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e18cb5dea118a176)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e18cb5dea118a176)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e18cb5dea118a176)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e18cb5dea118a176)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e18cb5dea118a176)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e18cb5dea118a176)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e18cb5dea118a176)]
    fn reference_e18cb5dea118a176(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e18cb5dea118a176"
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
                criterion::BenchmarkId::new(NATIVE_3A95696382EFBC69.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3a95696382efbc69(regime);
                    bencher.iter(|| native_3a95696382efbc69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3A95696382EFBC69.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3a95696382efbc69(regime);
                    bencher.iter(|| rust_3a95696382efbc69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3A95696382EFBC69.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3a95696382efbc69(regime);
                    bencher.iter(|| reference_3a95696382efbc69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3EA188F047326FA0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3ea188f047326fa0(regime);
                    bencher.iter(|| native_3ea188f047326fa0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3EA188F047326FA0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3ea188f047326fa0(regime);
                    bencher.iter(|| rust_3ea188f047326fa0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3EA188F047326FA0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3ea188f047326fa0(regime);
                    bencher.iter(|| reference_3ea188f047326fa0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3EF1759A5568B3C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3ef1759a5568b3c4(regime);
                    bencher.iter(|| native_3ef1759a5568b3c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3EF1759A5568B3C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3ef1759a5568b3c4(regime);
                    bencher.iter(|| rust_3ef1759a5568b3c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3EF1759A5568B3C4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3ef1759a5568b3c4(regime);
                    bencher.iter(|| reference_3ef1759a5568b3c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4188FE54A7657708.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4188fe54a7657708(regime);
                    bencher.iter(|| native_4188fe54a7657708(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4188FE54A7657708.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4188fe54a7657708(regime);
                    bencher.iter(|| rust_4188fe54a7657708(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4188FE54A7657708.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4188fe54a7657708(regime);
                    bencher.iter(|| reference_4188fe54a7657708(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_498F7925A6A89E52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_498f7925a6a89e52(regime);
                    bencher.iter(|| native_498f7925a6a89e52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_498F7925A6A89E52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_498f7925a6a89e52(regime);
                    bencher.iter(|| rust_498f7925a6a89e52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_498F7925A6A89E52.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_498f7925a6a89e52(regime);
                    bencher.iter(|| reference_498f7925a6a89e52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4AA3DEE4461BA67C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4aa3dee4461ba67c(regime);
                    bencher.iter(|| native_4aa3dee4461ba67c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4AA3DEE4461BA67C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4aa3dee4461ba67c(regime);
                    bencher.iter(|| rust_4aa3dee4461ba67c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4AA3DEE4461BA67C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4aa3dee4461ba67c(regime);
                    bencher.iter(|| reference_4aa3dee4461ba67c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4F5B8EF693F5FF23.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4f5b8ef693f5ff23(regime);
                    bencher.iter(|| native_4f5b8ef693f5ff23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4F5B8EF693F5FF23.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4f5b8ef693f5ff23(regime);
                    bencher.iter(|| rust_4f5b8ef693f5ff23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4F5B8EF693F5FF23.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4f5b8ef693f5ff23(regime);
                    bencher.iter(|| reference_4f5b8ef693f5ff23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_540614BE6D46CD51.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_540614be6d46cd51(regime);
                    bencher.iter(|| native_540614be6d46cd51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_540614BE6D46CD51.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_540614be6d46cd51(regime);
                    bencher.iter(|| rust_540614be6d46cd51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_540614BE6D46CD51.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_540614be6d46cd51(regime);
                    bencher.iter(|| reference_540614be6d46cd51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6303058DB16844C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6303058db16844c0(regime);
                    bencher.iter(|| native_6303058db16844c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6303058DB16844C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6303058db16844c0(regime);
                    bencher.iter(|| rust_6303058db16844c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6303058DB16844C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6303058db16844c0(regime);
                    bencher.iter(|| reference_6303058db16844c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_630F614C6ADF2236.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_630f614c6adf2236(regime);
                    bencher.iter(|| native_630f614c6adf2236(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_630F614C6ADF2236.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_630f614c6adf2236(regime);
                    bencher.iter(|| rust_630f614c6adf2236(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_630F614C6ADF2236.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_630f614c6adf2236(regime);
                    bencher.iter(|| reference_630f614c6adf2236(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_675378C6CEC2874F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_675378c6cec2874f(regime);
                    bencher.iter(|| native_675378c6cec2874f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_675378C6CEC2874F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_675378c6cec2874f(regime);
                    bencher.iter(|| rust_675378c6cec2874f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_675378C6CEC2874F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_675378c6cec2874f(regime);
                    bencher.iter(|| reference_675378c6cec2874f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6C1573A30BCC9571.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6c1573a30bcc9571(regime);
                    bencher.iter(|| native_6c1573a30bcc9571(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6C1573A30BCC9571.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6c1573a30bcc9571(regime);
                    bencher.iter(|| rust_6c1573a30bcc9571(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6C1573A30BCC9571.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6c1573a30bcc9571(regime);
                    bencher.iter(|| reference_6c1573a30bcc9571(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_724DE43C676A5BBC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_724de43c676a5bbc(regime);
                    bencher.iter(|| native_724de43c676a5bbc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_724DE43C676A5BBC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_724de43c676a5bbc(regime);
                    bencher.iter(|| rust_724de43c676a5bbc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_724DE43C676A5BBC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_724de43c676a5bbc(regime);
                    bencher.iter(|| reference_724de43c676a5bbc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7A1D8AE3CF704795.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7a1d8ae3cf704795(regime);
                    bencher.iter(|| native_7a1d8ae3cf704795(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7A1D8AE3CF704795.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7a1d8ae3cf704795(regime);
                    bencher.iter(|| rust_7a1d8ae3cf704795(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A1D8AE3CF704795.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a1d8ae3cf704795(regime);
                    bencher.iter(|| reference_7a1d8ae3cf704795(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7C0D23154BD50589.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7c0d23154bd50589(regime);
                    bencher.iter(|| native_7c0d23154bd50589(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7C0D23154BD50589.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7c0d23154bd50589(regime);
                    bencher.iter(|| rust_7c0d23154bd50589(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7C0D23154BD50589.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7c0d23154bd50589(regime);
                    bencher.iter(|| reference_7c0d23154bd50589(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7EB5819B7BDC4BF9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7eb5819b7bdc4bf9(regime);
                    bencher.iter(|| native_7eb5819b7bdc4bf9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7EB5819B7BDC4BF9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7eb5819b7bdc4bf9(regime);
                    bencher.iter(|| rust_7eb5819b7bdc4bf9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7EB5819B7BDC4BF9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7eb5819b7bdc4bf9(regime);
                    bencher.iter(|| reference_7eb5819b7bdc4bf9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8C5784AF38B47ED5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8c5784af38b47ed5(regime);
                    bencher.iter(|| native_8c5784af38b47ed5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8C5784AF38B47ED5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8c5784af38b47ed5(regime);
                    bencher.iter(|| rust_8c5784af38b47ed5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8C5784AF38B47ED5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8c5784af38b47ed5(regime);
                    bencher.iter(|| reference_8c5784af38b47ed5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8D8DFF32061DC476.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8d8dff32061dc476(regime);
                    bencher.iter(|| native_8d8dff32061dc476(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8D8DFF32061DC476.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8d8dff32061dc476(regime);
                    bencher.iter(|| rust_8d8dff32061dc476(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8D8DFF32061DC476.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8d8dff32061dc476(regime);
                    bencher.iter(|| reference_8d8dff32061dc476(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_948D830E01881BEC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_948d830e01881bec(regime);
                    bencher.iter(|| native_948d830e01881bec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_948D830E01881BEC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_948d830e01881bec(regime);
                    bencher.iter(|| rust_948d830e01881bec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_948D830E01881BEC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_948d830e01881bec(regime);
                    bencher.iter(|| reference_948d830e01881bec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9926BDC5BBB04D11.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9926bdc5bbb04d11(regime);
                    bencher.iter(|| native_9926bdc5bbb04d11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9926BDC5BBB04D11.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9926bdc5bbb04d11(regime);
                    bencher.iter(|| rust_9926bdc5bbb04d11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9926BDC5BBB04D11.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9926bdc5bbb04d11(regime);
                    bencher.iter(|| reference_9926bdc5bbb04d11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9CDCBB7402479AEC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9cdcbb7402479aec(regime);
                    bencher.iter(|| native_9cdcbb7402479aec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9CDCBB7402479AEC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9cdcbb7402479aec(regime);
                    bencher.iter(|| rust_9cdcbb7402479aec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9CDCBB7402479AEC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9cdcbb7402479aec(regime);
                    bencher.iter(|| reference_9cdcbb7402479aec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9E8DCBDEC2401385.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9e8dcbdec2401385(regime);
                    bencher.iter(|| native_9e8dcbdec2401385(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9E8DCBDEC2401385.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9e8dcbdec2401385(regime);
                    bencher.iter(|| rust_9e8dcbdec2401385(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9E8DCBDEC2401385.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9e8dcbdec2401385(regime);
                    bencher.iter(|| reference_9e8dcbdec2401385(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A255338376288F06.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a255338376288f06(regime);
                    bencher.iter(|| native_a255338376288f06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A255338376288F06.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a255338376288f06(regime);
                    bencher.iter(|| rust_a255338376288f06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A255338376288F06.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a255338376288f06(regime);
                    bencher.iter(|| reference_a255338376288f06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A57E7B95496EAC49.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a57e7b95496eac49(regime);
                    bencher.iter(|| native_a57e7b95496eac49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A57E7B95496EAC49.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a57e7b95496eac49(regime);
                    bencher.iter(|| rust_a57e7b95496eac49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A57E7B95496EAC49.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a57e7b95496eac49(regime);
                    bencher.iter(|| reference_a57e7b95496eac49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A61E6BD16B3626D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a61e6bd16b3626d1(regime);
                    bencher.iter(|| native_a61e6bd16b3626d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A61E6BD16B3626D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a61e6bd16b3626d1(regime);
                    bencher.iter(|| rust_a61e6bd16b3626d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A61E6BD16B3626D1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a61e6bd16b3626d1(regime);
                    bencher.iter(|| reference_a61e6bd16b3626d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BEE8B3DA2493926D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bee8b3da2493926d(regime);
                    bencher.iter(|| native_bee8b3da2493926d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BEE8B3DA2493926D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bee8b3da2493926d(regime);
                    bencher.iter(|| rust_bee8b3da2493926d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BEE8B3DA2493926D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bee8b3da2493926d(regime);
                    bencher.iter(|| reference_bee8b3da2493926d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BF9C18122860D206.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bf9c18122860d206(regime);
                    bencher.iter(|| native_bf9c18122860d206(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BF9C18122860D206.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bf9c18122860d206(regime);
                    bencher.iter(|| rust_bf9c18122860d206(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BF9C18122860D206.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bf9c18122860d206(regime);
                    bencher.iter(|| reference_bf9c18122860d206(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BFED885CE4762AF9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bfed885ce4762af9(regime);
                    bencher.iter(|| native_bfed885ce4762af9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BFED885CE4762AF9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bfed885ce4762af9(regime);
                    bencher.iter(|| rust_bfed885ce4762af9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BFED885CE4762AF9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bfed885ce4762af9(regime);
                    bencher.iter(|| reference_bfed885ce4762af9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C5B96024B10949B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c5b96024b10949b5(regime);
                    bencher.iter(|| native_c5b96024b10949b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C5B96024B10949B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c5b96024b10949b5(regime);
                    bencher.iter(|| rust_c5b96024b10949b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C5B96024B10949B5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c5b96024b10949b5(regime);
                    bencher.iter(|| reference_c5b96024b10949b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C64237ECAA11122A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c64237ecaa11122a(regime);
                    bencher.iter(|| native_c64237ecaa11122a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C64237ECAA11122A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c64237ecaa11122a(regime);
                    bencher.iter(|| rust_c64237ecaa11122a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C64237ECAA11122A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c64237ecaa11122a(regime);
                    bencher.iter(|| reference_c64237ecaa11122a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DDFA50A15F2CD2B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ddfa50a15f2cd2b2(regime);
                    bencher.iter(|| native_ddfa50a15f2cd2b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DDFA50A15F2CD2B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ddfa50a15f2cd2b2(regime);
                    bencher.iter(|| rust_ddfa50a15f2cd2b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DDFA50A15F2CD2B2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ddfa50a15f2cd2b2(regime);
                    bencher.iter(|| reference_ddfa50a15f2cd2b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E18CB5DEA118A176.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e18cb5dea118a176(regime);
                    bencher.iter(|| native_e18cb5dea118a176(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E18CB5DEA118A176.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e18cb5dea118a176(regime);
                    bencher.iter(|| rust_e18cb5dea118a176(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E18CB5DEA118A176.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e18cb5dea118a176(regime);
                    bencher.iter(|| reference_e18cb5dea118a176(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_3A95696382EFBC69 , RUST_3A95696382EFBC69 , REFERENCE_3A95696382EFBC69 , NATIVE_3EA188F047326FA0 , RUST_3EA188F047326FA0 , REFERENCE_3EA188F047326FA0 , NATIVE_3EF1759A5568B3C4 , RUST_3EF1759A5568B3C4 , REFERENCE_3EF1759A5568B3C4 , NATIVE_4188FE54A7657708 , RUST_4188FE54A7657708 , REFERENCE_4188FE54A7657708 , NATIVE_498F7925A6A89E52 , RUST_498F7925A6A89E52 , REFERENCE_498F7925A6A89E52 , NATIVE_4AA3DEE4461BA67C , RUST_4AA3DEE4461BA67C , REFERENCE_4AA3DEE4461BA67C , NATIVE_4F5B8EF693F5FF23 , RUST_4F5B8EF693F5FF23 , REFERENCE_4F5B8EF693F5FF23 , NATIVE_540614BE6D46CD51 , RUST_540614BE6D46CD51 , REFERENCE_540614BE6D46CD51 , NATIVE_6303058DB16844C0 , RUST_6303058DB16844C0 , REFERENCE_6303058DB16844C0 , NATIVE_630F614C6ADF2236 , RUST_630F614C6ADF2236 , REFERENCE_630F614C6ADF2236 , NATIVE_675378C6CEC2874F , RUST_675378C6CEC2874F , REFERENCE_675378C6CEC2874F , NATIVE_6C1573A30BCC9571 , RUST_6C1573A30BCC9571 , REFERENCE_6C1573A30BCC9571 , NATIVE_724DE43C676A5BBC , RUST_724DE43C676A5BBC , REFERENCE_724DE43C676A5BBC , NATIVE_7A1D8AE3CF704795 , RUST_7A1D8AE3CF704795 , REFERENCE_7A1D8AE3CF704795 , NATIVE_7C0D23154BD50589 , RUST_7C0D23154BD50589 , REFERENCE_7C0D23154BD50589 , NATIVE_7EB5819B7BDC4BF9 , RUST_7EB5819B7BDC4BF9 , REFERENCE_7EB5819B7BDC4BF9 , NATIVE_8C5784AF38B47ED5 , RUST_8C5784AF38B47ED5 , REFERENCE_8C5784AF38B47ED5 , NATIVE_8D8DFF32061DC476 , RUST_8D8DFF32061DC476 , REFERENCE_8D8DFF32061DC476 , NATIVE_948D830E01881BEC , RUST_948D830E01881BEC , REFERENCE_948D830E01881BEC , NATIVE_9926BDC5BBB04D11 , RUST_9926BDC5BBB04D11 , REFERENCE_9926BDC5BBB04D11 , NATIVE_9CDCBB7402479AEC , RUST_9CDCBB7402479AEC , REFERENCE_9CDCBB7402479AEC , NATIVE_9E8DCBDEC2401385 , RUST_9E8DCBDEC2401385 , REFERENCE_9E8DCBDEC2401385 , NATIVE_A255338376288F06 , RUST_A255338376288F06 , REFERENCE_A255338376288F06 , NATIVE_A57E7B95496EAC49 , RUST_A57E7B95496EAC49 , REFERENCE_A57E7B95496EAC49 , NATIVE_A61E6BD16B3626D1 , RUST_A61E6BD16B3626D1 , REFERENCE_A61E6BD16B3626D1 , NATIVE_BEE8B3DA2493926D , RUST_BEE8B3DA2493926D , REFERENCE_BEE8B3DA2493926D , NATIVE_BF9C18122860D206 , RUST_BF9C18122860D206 , REFERENCE_BF9C18122860D206 , NATIVE_BFED885CE4762AF9 , RUST_BFED885CE4762AF9 , REFERENCE_BFED885CE4762AF9 , NATIVE_C5B96024B10949B5 , RUST_C5B96024B10949B5 , REFERENCE_C5B96024B10949B5 , NATIVE_C64237ECAA11122A , RUST_C64237ECAA11122A , REFERENCE_C64237ECAA11122A , NATIVE_DDFA50A15F2CD2B2 , RUST_DDFA50A15F2CD2B2 , REFERENCE_DDFA50A15F2CD2B2 , NATIVE_E18CB5DEA118A176 , RUST_E18CB5DEA118A176 , REFERENCE_E18CB5DEA118A176] , } , } ,);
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
