//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_006";
regexity::regex!(Native0, "(POLARIS)/(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(POLARIS)/(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "(Rackspace Monitoring)/(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "(Rackspace Monitoring)/(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(OLPC)/Update(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(OLPC)/Update(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(NCSA_Mosaic)/(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(NCSA_Mosaic)/(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "(PingdomPageSpeed)/(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(PingdomPageSpeed)/(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "(Fennec)/(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(Fennec)/(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "(Opera)/(\\d+)\\.(\\d+).{1,100}Opera Mobi",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "(Opera)/(\\d+)\\.(\\d+).{1,100}Opera Mobi",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "(Android) (\\d+)(?:\\.(\\d+)).*CrKey",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "(Android) (\\d+)(?:\\.(\\d+)).*CrKey",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "(ZDM)/(\\d+)\\.(\\d+)[; ]?", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(ZDM)/(\\d+)\\.(\\d+)[; ]?", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "(MSIE) (\\d+)\\.(\\d+).{0,100}XBLWP7",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "(MSIE) (\\d+)\\.(\\d+).{0,100}XBLWP7",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "(Fennec)/(\\d+)\\.(\\d+)\\.?([ab]?\\d+[a-z]*)",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "(Fennec)/(\\d+)\\.(\\d+)\\.?([ab]?\\d+[a-z]*)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "(BrowserNG)/(\\d+)\\.(\\d+).(\\d+)",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "(BrowserNG)/(\\d+)\\.(\\d+).(\\d+)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "(NokiaBrowser)/(\\d+)\\.(\\d+).(\\d+)",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "(NokiaBrowser)/(\\d+)\\.(\\d+).(\\d+)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "(Snowshoe)/(\\d+)\\.(\\d+).(\\d+)",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "(Snowshoe)/(\\d+)\\.(\\d+).(\\d+)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "(NokiaBrowser)/(\\d+)\\.(\\d+).(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "(NokiaBrowser)/(\\d+)\\.(\\d+).(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "(Evolution)/(\\d+)\\.(\\d+)\\.(\\d+\\.\\d+)",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "(Evolution)/(\\d+)\\.(\\d+)\\.(\\d+\\.\\d+)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "(Telegram-Android)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "(Telegram-Android)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "(Line)/(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "(Line)/(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "(LikeWise)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "(LikeWise)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "(Navigator)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "(Navigator)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "(chromeframe)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "(chromeframe)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "(AdobeCEP)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "(AdobeCEP)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "(OMI)/(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "(OMI)/(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "(QuickTime)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "(QuickTime)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "(Herring)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "(Herring)/(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "(konqueror)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "(konqueror)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "(BacaBerita App)\\/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "(BacaBerita App)\\/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "(RockMelt)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "(RockMelt)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "(arcgis-explorer)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "(arcgis-explorer)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "(OpenWave)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "(OpenWave)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "(Wolvic)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "(Wolvic)/(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "(minio-go)/v(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "(minio-go)/v(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2083usize,
        id: "dddd9b146ebc36ab",
        pattern: "(POLARIS)/(\\d+)\\.(\\d+)",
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
        index: 2128usize,
        id: "e22d30ae3918bcf6",
        pattern: "(Rackspace Monitoring)/(\\d+)\\.(\\d+)",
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
        index: 2059usize,
        id: "f21b2ba5b63d4d6e",
        pattern: "(OLPC)/Update(\\d+)\\.(\\d+)",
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
        index: 2039usize,
        id: "f25237e05667d64f",
        pattern: "(NCSA_Mosaic)/(\\d+)\\.(\\d+)",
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
        index: 2089usize,
        id: "f5e89ab8baf939bb",
        pattern: "(PingdomPageSpeed)/(\\d+)\\.(\\d+)",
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
        index: 1942usize,
        id: "fe338c74c92f5130",
        pattern: "(Fennec)/(\\d+)\\.(\\d+)",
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
        index: 2076usize,
        id: "2a068287c5a3af50",
        pattern: "(Opera)/(\\d+)\\.(\\d+).{1,100}Opera Mobi",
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
        index: 1819usize,
        id: "b10f4d7fc59277d5",
        pattern: "(Android) (\\d+)(?:\\.(\\d+)).*CrKey",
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
        index: 2269usize,
        id: "108221a68dcd360c",
        pattern: "(ZDM)/(\\d+)\\.(\\d+)[; ]?",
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
        index: 2023usize,
        id: "25c1eb10268b1d29",
        pattern: "(MSIE) (\\d+)\\.(\\d+).{0,100}XBLWP7",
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
        index: 1944usize,
        id: "72d650bdbf3444a9",
        pattern: "(Fennec)/(\\d+)\\.(\\d+)\\.?([ab]?\\d+[a-z]*)",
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
        index: 1857usize,
        id: "0397a845efb6acb6",
        pattern: "(BrowserNG)/(\\d+)\\.(\\d+).(\\d+)",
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
        index: 2050usize,
        id: "14e830d72fbe35d1",
        pattern: "(NokiaBrowser)/(\\d+)\\.(\\d+).(\\d+)",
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
        index: 2167usize,
        id: "e7b34795726a7fc3",
        pattern: "(Snowshoe)/(\\d+)\\.(\\d+).(\\d+)",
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
        index: 2051usize,
        id: "957ebf093a568a85",
        pattern: "(NokiaBrowser)/(\\d+)\\.(\\d+).(\\d+)\\.(\\d+)",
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
        index: 1932usize,
        id: "e4537ae18dd15223",
        pattern: "(Evolution)/(\\d+)\\.(\\d+)\\.(\\d+\\.\\d+)",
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
        index: 2182usize,
        id: "041ae6793fb07946",
        pattern: "(Telegram-Android)/(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 2011usize,
        id: "065578ee80c7ec13",
        pattern: "(Line)/(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 2010usize,
        id: "0cebdab7a6141030",
        pattern: "(LikeWise)/(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 2043usize,
        id: "0e09c5bd7599580c",
        pattern: "(Navigator)/(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 3021usize,
        id: "11b4ce40001b61b2",
        pattern: "(chromeframe)/(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 1813usize,
        id: "15d781bc7b827cda",
        pattern: "(AdobeCEP)/(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 2060usize,
        id: "1aa82acf4618a46a",
        pattern: "(OMI)/(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 2119usize,
        id: "209a20ad9d043058",
        pattern: "(QuickTime)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 1975usize,
        id: "2360737936e2de20",
        pattern: "(Herring)/(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 3115usize,
        id: "249b5ef1d5b4c7db",
        pattern: "(konqueror)/(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 1846usize,
        id: "2856778635f99480",
        pattern: "(BacaBerita App)\\/(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 2134usize,
        id: "2f800a6abb577ca8",
        pattern: "(RockMelt)/(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 3001usize,
        id: "3079e90811027d46",
        pattern: "(arcgis-explorer)/(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 2073usize,
        id: "375e041c5838cd42",
        pattern: "(OpenWave)/(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 2262usize,
        id: "38fa5f9af1a0a5ed",
        pattern: "(Wolvic)/(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 3147usize,
        id: "3a8b592d43b64318",
        pattern: "(minio-go)/v(\\d+)\\.(\\d+)\\.(\\d+)",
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
    fn setup_native_dddd9b146ebc36ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DDDD9B146EBC36AB,
        GROUP_NAME,
        "count_pcre_polaris_d_d_dddd9b146ebc36ab"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dddd9b146ebc36ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dddd9b146ebc36ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dddd9b146ebc36ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dddd9b146ebc36ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dddd9b146ebc36ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dddd9b146ebc36ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dddd9b146ebc36ab)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dddd9b146ebc36ab)]
    #[bench::space_run(args = (8usize), setup = setup_native_dddd9b146ebc36ab)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dddd9b146ebc36ab)]
    #[bench::alternating(args = (10usize), setup = setup_native_dddd9b146ebc36ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dddd9b146ebc36ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dddd9b146ebc36ab)]
    fn native_dddd9b146ebc36ab(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dddd9b146ebc36ab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dddd9b146ebc36ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DDDD9B146EBC36AB,
        GROUP_NAME,
        "count_rust_polaris_d_d_dddd9b146ebc36ab"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dddd9b146ebc36ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dddd9b146ebc36ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dddd9b146ebc36ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dddd9b146ebc36ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dddd9b146ebc36ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dddd9b146ebc36ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dddd9b146ebc36ab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dddd9b146ebc36ab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dddd9b146ebc36ab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dddd9b146ebc36ab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dddd9b146ebc36ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dddd9b146ebc36ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dddd9b146ebc36ab)]
    fn rust_dddd9b146ebc36ab(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dddd9b146ebc36ab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dddd9b146ebc36ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DDDD9B146EBC36AB,
        GROUP_NAME,
        "count_rust_polaris_d_d_dddd9b146ebc36ab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dddd9b146ebc36ab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dddd9b146ebc36ab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dddd9b146ebc36ab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dddd9b146ebc36ab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dddd9b146ebc36ab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dddd9b146ebc36ab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dddd9b146ebc36ab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dddd9b146ebc36ab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dddd9b146ebc36ab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dddd9b146ebc36ab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dddd9b146ebc36ab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dddd9b146ebc36ab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dddd9b146ebc36ab)]
    fn reference_dddd9b146ebc36ab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dddd9b146ebc36ab"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e22d30ae3918bcf6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E22D30AE3918BCF6,
        GROUP_NAME,
        "count_pcre_rackspace_monitoring_d_d_e22d30ae3918bcf6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e22d30ae3918bcf6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e22d30ae3918bcf6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e22d30ae3918bcf6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e22d30ae3918bcf6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e22d30ae3918bcf6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e22d30ae3918bcf6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e22d30ae3918bcf6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e22d30ae3918bcf6)]
    #[bench::space_run(args = (8usize), setup = setup_native_e22d30ae3918bcf6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e22d30ae3918bcf6)]
    #[bench::alternating(args = (10usize), setup = setup_native_e22d30ae3918bcf6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e22d30ae3918bcf6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e22d30ae3918bcf6)]
    fn native_e22d30ae3918bcf6(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e22d30ae3918bcf6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e22d30ae3918bcf6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E22D30AE3918BCF6,
        GROUP_NAME,
        "count_rust_rackspace_monitoring_d_d_e22d30ae3918bcf6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e22d30ae3918bcf6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e22d30ae3918bcf6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e22d30ae3918bcf6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e22d30ae3918bcf6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e22d30ae3918bcf6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e22d30ae3918bcf6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e22d30ae3918bcf6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e22d30ae3918bcf6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e22d30ae3918bcf6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e22d30ae3918bcf6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e22d30ae3918bcf6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e22d30ae3918bcf6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e22d30ae3918bcf6)]
    fn rust_e22d30ae3918bcf6(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e22d30ae3918bcf6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e22d30ae3918bcf6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E22D30AE3918BCF6,
        GROUP_NAME,
        "count_rust_rackspace_monitoring_d_d_e22d30ae3918bcf6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e22d30ae3918bcf6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e22d30ae3918bcf6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e22d30ae3918bcf6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e22d30ae3918bcf6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e22d30ae3918bcf6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e22d30ae3918bcf6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e22d30ae3918bcf6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e22d30ae3918bcf6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e22d30ae3918bcf6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e22d30ae3918bcf6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e22d30ae3918bcf6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e22d30ae3918bcf6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e22d30ae3918bcf6)]
    fn reference_e22d30ae3918bcf6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e22d30ae3918bcf6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f21b2ba5b63d4d6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F21B2BA5B63D4D6E,
        GROUP_NAME,
        "count_pcre_olpc_update_d_d_f21b2ba5b63d4d6e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f21b2ba5b63d4d6e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f21b2ba5b63d4d6e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f21b2ba5b63d4d6e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f21b2ba5b63d4d6e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f21b2ba5b63d4d6e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f21b2ba5b63d4d6e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f21b2ba5b63d4d6e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f21b2ba5b63d4d6e)]
    #[bench::space_run(args = (8usize), setup = setup_native_f21b2ba5b63d4d6e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f21b2ba5b63d4d6e)]
    #[bench::alternating(args = (10usize), setup = setup_native_f21b2ba5b63d4d6e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f21b2ba5b63d4d6e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f21b2ba5b63d4d6e)]
    fn native_f21b2ba5b63d4d6e(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f21b2ba5b63d4d6e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f21b2ba5b63d4d6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F21B2BA5B63D4D6E,
        GROUP_NAME,
        "count_rust_olpc_update_d_d_f21b2ba5b63d4d6e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f21b2ba5b63d4d6e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f21b2ba5b63d4d6e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f21b2ba5b63d4d6e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f21b2ba5b63d4d6e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f21b2ba5b63d4d6e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f21b2ba5b63d4d6e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f21b2ba5b63d4d6e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f21b2ba5b63d4d6e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f21b2ba5b63d4d6e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f21b2ba5b63d4d6e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f21b2ba5b63d4d6e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f21b2ba5b63d4d6e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f21b2ba5b63d4d6e)]
    fn rust_f21b2ba5b63d4d6e(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f21b2ba5b63d4d6e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f21b2ba5b63d4d6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F21B2BA5B63D4D6E,
        GROUP_NAME,
        "count_rust_olpc_update_d_d_f21b2ba5b63d4d6e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f21b2ba5b63d4d6e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f21b2ba5b63d4d6e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f21b2ba5b63d4d6e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f21b2ba5b63d4d6e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f21b2ba5b63d4d6e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f21b2ba5b63d4d6e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f21b2ba5b63d4d6e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f21b2ba5b63d4d6e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f21b2ba5b63d4d6e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f21b2ba5b63d4d6e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f21b2ba5b63d4d6e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f21b2ba5b63d4d6e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f21b2ba5b63d4d6e)]
    fn reference_f21b2ba5b63d4d6e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f21b2ba5b63d4d6e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f25237e05667d64f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F25237E05667D64F,
        GROUP_NAME,
        "count_pcre_ncsa_mosaic_d_d_f25237e05667d64f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f25237e05667d64f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f25237e05667d64f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f25237e05667d64f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f25237e05667d64f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f25237e05667d64f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f25237e05667d64f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f25237e05667d64f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f25237e05667d64f)]
    #[bench::space_run(args = (8usize), setup = setup_native_f25237e05667d64f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f25237e05667d64f)]
    #[bench::alternating(args = (10usize), setup = setup_native_f25237e05667d64f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f25237e05667d64f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f25237e05667d64f)]
    fn native_f25237e05667d64f(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f25237e05667d64f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f25237e05667d64f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F25237E05667D64F,
        GROUP_NAME,
        "count_rust_ncsa_mosaic_d_d_f25237e05667d64f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f25237e05667d64f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f25237e05667d64f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f25237e05667d64f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f25237e05667d64f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f25237e05667d64f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f25237e05667d64f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f25237e05667d64f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f25237e05667d64f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f25237e05667d64f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f25237e05667d64f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f25237e05667d64f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f25237e05667d64f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f25237e05667d64f)]
    fn rust_f25237e05667d64f(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f25237e05667d64f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f25237e05667d64f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F25237E05667D64F,
        GROUP_NAME,
        "count_rust_ncsa_mosaic_d_d_f25237e05667d64f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f25237e05667d64f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f25237e05667d64f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f25237e05667d64f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f25237e05667d64f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f25237e05667d64f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f25237e05667d64f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f25237e05667d64f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f25237e05667d64f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f25237e05667d64f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f25237e05667d64f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f25237e05667d64f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f25237e05667d64f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f25237e05667d64f)]
    fn reference_f25237e05667d64f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f25237e05667d64f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f5e89ab8baf939bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F5E89AB8BAF939BB,
        GROUP_NAME,
        "count_pcre_pingdompagespeed_d_d_f5e89ab8baf939bb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f5e89ab8baf939bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f5e89ab8baf939bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f5e89ab8baf939bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f5e89ab8baf939bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f5e89ab8baf939bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f5e89ab8baf939bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f5e89ab8baf939bb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f5e89ab8baf939bb)]
    #[bench::space_run(args = (8usize), setup = setup_native_f5e89ab8baf939bb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f5e89ab8baf939bb)]
    #[bench::alternating(args = (10usize), setup = setup_native_f5e89ab8baf939bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f5e89ab8baf939bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f5e89ab8baf939bb)]
    fn native_f5e89ab8baf939bb(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f5e89ab8baf939bb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f5e89ab8baf939bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F5E89AB8BAF939BB,
        GROUP_NAME,
        "count_rust_pingdompagespeed_d_d_f5e89ab8baf939bb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f5e89ab8baf939bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f5e89ab8baf939bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f5e89ab8baf939bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f5e89ab8baf939bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f5e89ab8baf939bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f5e89ab8baf939bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f5e89ab8baf939bb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f5e89ab8baf939bb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f5e89ab8baf939bb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f5e89ab8baf939bb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f5e89ab8baf939bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f5e89ab8baf939bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f5e89ab8baf939bb)]
    fn rust_f5e89ab8baf939bb(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f5e89ab8baf939bb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f5e89ab8baf939bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F5E89AB8BAF939BB,
        GROUP_NAME,
        "count_rust_pingdompagespeed_d_d_f5e89ab8baf939bb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f5e89ab8baf939bb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f5e89ab8baf939bb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f5e89ab8baf939bb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f5e89ab8baf939bb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f5e89ab8baf939bb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f5e89ab8baf939bb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f5e89ab8baf939bb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f5e89ab8baf939bb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f5e89ab8baf939bb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f5e89ab8baf939bb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f5e89ab8baf939bb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f5e89ab8baf939bb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f5e89ab8baf939bb)]
    fn reference_f5e89ab8baf939bb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f5e89ab8baf939bb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fe338c74c92f5130(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FE338C74C92F5130,
        GROUP_NAME,
        "count_pcre_fennec_d_d_fe338c74c92f5130"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fe338c74c92f5130)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fe338c74c92f5130)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fe338c74c92f5130)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fe338c74c92f5130)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fe338c74c92f5130)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fe338c74c92f5130)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fe338c74c92f5130)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fe338c74c92f5130)]
    #[bench::space_run(args = (8usize), setup = setup_native_fe338c74c92f5130)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fe338c74c92f5130)]
    #[bench::alternating(args = (10usize), setup = setup_native_fe338c74c92f5130)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fe338c74c92f5130)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fe338c74c92f5130)]
    fn native_fe338c74c92f5130(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fe338c74c92f5130"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fe338c74c92f5130(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FE338C74C92F5130,
        GROUP_NAME,
        "count_rust_fennec_d_d_fe338c74c92f5130"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fe338c74c92f5130)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fe338c74c92f5130)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fe338c74c92f5130)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fe338c74c92f5130)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fe338c74c92f5130)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fe338c74c92f5130)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fe338c74c92f5130)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fe338c74c92f5130)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fe338c74c92f5130)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fe338c74c92f5130)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fe338c74c92f5130)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fe338c74c92f5130)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fe338c74c92f5130)]
    fn rust_fe338c74c92f5130(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fe338c74c92f5130"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fe338c74c92f5130(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FE338C74C92F5130,
        GROUP_NAME,
        "count_rust_fennec_d_d_fe338c74c92f5130"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fe338c74c92f5130)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fe338c74c92f5130)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fe338c74c92f5130)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fe338c74c92f5130)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fe338c74c92f5130)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fe338c74c92f5130)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fe338c74c92f5130)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fe338c74c92f5130)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fe338c74c92f5130)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fe338c74c92f5130)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fe338c74c92f5130)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fe338c74c92f5130)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fe338c74c92f5130)]
    fn reference_fe338c74c92f5130(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fe338c74c92f5130"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2a068287c5a3af50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2A068287C5A3AF50,
        GROUP_NAME,
        "count_pcre_opera_d_d_1_2a068287c5a3af50"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2a068287c5a3af50)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2a068287c5a3af50)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2a068287c5a3af50)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2a068287c5a3af50)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2a068287c5a3af50)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2a068287c5a3af50)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2a068287c5a3af50)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2a068287c5a3af50)]
    #[bench::space_run(args = (8usize), setup = setup_native_2a068287c5a3af50)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2a068287c5a3af50)]
    #[bench::alternating(args = (10usize), setup = setup_native_2a068287c5a3af50)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2a068287c5a3af50)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2a068287c5a3af50)]
    fn native_2a068287c5a3af50(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2a068287c5a3af50"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2a068287c5a3af50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2A068287C5A3AF50,
        GROUP_NAME,
        "count_rust_opera_d_d_1_2a068287c5a3af50"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2a068287c5a3af50)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2a068287c5a3af50)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2a068287c5a3af50)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2a068287c5a3af50)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2a068287c5a3af50)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2a068287c5a3af50)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2a068287c5a3af50)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2a068287c5a3af50)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2a068287c5a3af50)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2a068287c5a3af50)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2a068287c5a3af50)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2a068287c5a3af50)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2a068287c5a3af50)]
    fn rust_2a068287c5a3af50(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2a068287c5a3af50"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2a068287c5a3af50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2A068287C5A3AF50,
        GROUP_NAME,
        "count_rust_opera_d_d_1_2a068287c5a3af50"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2a068287c5a3af50)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2a068287c5a3af50)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2a068287c5a3af50)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2a068287c5a3af50)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2a068287c5a3af50)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2a068287c5a3af50)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2a068287c5a3af50)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2a068287c5a3af50)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2a068287c5a3af50)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2a068287c5a3af50)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2a068287c5a3af50)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2a068287c5a3af50)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2a068287c5a3af50)]
    fn reference_2a068287c5a3af50(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2a068287c5a3af50"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b10f4d7fc59277d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B10F4D7FC59277D5,
        GROUP_NAME,
        "count_pcre_android_d_d_crkey_b10f4d7fc59277d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b10f4d7fc59277d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b10f4d7fc59277d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b10f4d7fc59277d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b10f4d7fc59277d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b10f4d7fc59277d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b10f4d7fc59277d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b10f4d7fc59277d5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b10f4d7fc59277d5)]
    #[bench::space_run(args = (8usize), setup = setup_native_b10f4d7fc59277d5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b10f4d7fc59277d5)]
    #[bench::alternating(args = (10usize), setup = setup_native_b10f4d7fc59277d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b10f4d7fc59277d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b10f4d7fc59277d5)]
    fn native_b10f4d7fc59277d5(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b10f4d7fc59277d5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b10f4d7fc59277d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B10F4D7FC59277D5,
        GROUP_NAME,
        "count_rust_android_d_d_crkey_b10f4d7fc59277d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b10f4d7fc59277d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b10f4d7fc59277d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b10f4d7fc59277d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b10f4d7fc59277d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b10f4d7fc59277d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b10f4d7fc59277d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b10f4d7fc59277d5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b10f4d7fc59277d5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b10f4d7fc59277d5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b10f4d7fc59277d5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b10f4d7fc59277d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b10f4d7fc59277d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b10f4d7fc59277d5)]
    fn rust_b10f4d7fc59277d5(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b10f4d7fc59277d5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b10f4d7fc59277d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B10F4D7FC59277D5,
        GROUP_NAME,
        "count_rust_android_d_d_crkey_b10f4d7fc59277d5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b10f4d7fc59277d5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b10f4d7fc59277d5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b10f4d7fc59277d5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b10f4d7fc59277d5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b10f4d7fc59277d5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b10f4d7fc59277d5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b10f4d7fc59277d5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b10f4d7fc59277d5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b10f4d7fc59277d5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b10f4d7fc59277d5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b10f4d7fc59277d5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b10f4d7fc59277d5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b10f4d7fc59277d5)]
    fn reference_b10f4d7fc59277d5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b10f4d7fc59277d5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_108221a68dcd360c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_108221A68DCD360C,
        GROUP_NAME,
        "count_pcre_zdm_d_d_108221a68dcd360c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_108221a68dcd360c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_108221a68dcd360c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_108221a68dcd360c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_108221a68dcd360c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_108221a68dcd360c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_108221a68dcd360c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_108221a68dcd360c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_108221a68dcd360c)]
    #[bench::space_run(args = (8usize), setup = setup_native_108221a68dcd360c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_108221a68dcd360c)]
    #[bench::alternating(args = (10usize), setup = setup_native_108221a68dcd360c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_108221a68dcd360c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_108221a68dcd360c)]
    fn native_108221a68dcd360c(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_108221a68dcd360c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_108221a68dcd360c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_108221A68DCD360C,
        GROUP_NAME,
        "count_rust_zdm_d_d_108221a68dcd360c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_108221a68dcd360c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_108221a68dcd360c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_108221a68dcd360c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_108221a68dcd360c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_108221a68dcd360c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_108221a68dcd360c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_108221a68dcd360c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_108221a68dcd360c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_108221a68dcd360c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_108221a68dcd360c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_108221a68dcd360c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_108221a68dcd360c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_108221a68dcd360c)]
    fn rust_108221a68dcd360c(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_108221a68dcd360c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_108221a68dcd360c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_108221A68DCD360C,
        GROUP_NAME,
        "count_rust_zdm_d_d_108221a68dcd360c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_108221a68dcd360c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_108221a68dcd360c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_108221a68dcd360c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_108221a68dcd360c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_108221a68dcd360c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_108221a68dcd360c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_108221a68dcd360c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_108221a68dcd360c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_108221a68dcd360c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_108221a68dcd360c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_108221a68dcd360c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_108221a68dcd360c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_108221a68dcd360c)]
    fn reference_108221a68dcd360c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_108221a68dcd360c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_25c1eb10268b1d29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_25C1EB10268B1D29,
        GROUP_NAME,
        "count_pcre_msie_d_d_0_25c1eb10268b1d29"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_25c1eb10268b1d29)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_25c1eb10268b1d29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_25c1eb10268b1d29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_25c1eb10268b1d29)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_25c1eb10268b1d29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_25c1eb10268b1d29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_25c1eb10268b1d29)]
    #[bench::zero_run(args = (7usize), setup = setup_native_25c1eb10268b1d29)]
    #[bench::space_run(args = (8usize), setup = setup_native_25c1eb10268b1d29)]
    #[bench::newline_run(args = (9usize), setup = setup_native_25c1eb10268b1d29)]
    #[bench::alternating(args = (10usize), setup = setup_native_25c1eb10268b1d29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_25c1eb10268b1d29)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_25c1eb10268b1d29)]
    fn native_25c1eb10268b1d29(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_25c1eb10268b1d29"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_25c1eb10268b1d29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_25C1EB10268B1D29,
        GROUP_NAME,
        "count_rust_msie_d_d_0_25c1eb10268b1d29"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_25c1eb10268b1d29)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_25c1eb10268b1d29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_25c1eb10268b1d29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_25c1eb10268b1d29)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_25c1eb10268b1d29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_25c1eb10268b1d29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_25c1eb10268b1d29)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_25c1eb10268b1d29)]
    #[bench::space_run(args = (8usize), setup = setup_rust_25c1eb10268b1d29)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_25c1eb10268b1d29)]
    #[bench::alternating(args = (10usize), setup = setup_rust_25c1eb10268b1d29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_25c1eb10268b1d29)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_25c1eb10268b1d29)]
    fn rust_25c1eb10268b1d29(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_25c1eb10268b1d29"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_25c1eb10268b1d29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_25C1EB10268B1D29,
        GROUP_NAME,
        "count_rust_msie_d_d_0_25c1eb10268b1d29"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_25c1eb10268b1d29)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_25c1eb10268b1d29)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_25c1eb10268b1d29)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_25c1eb10268b1d29)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_25c1eb10268b1d29)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_25c1eb10268b1d29)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_25c1eb10268b1d29)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_25c1eb10268b1d29)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_25c1eb10268b1d29)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_25c1eb10268b1d29)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_25c1eb10268b1d29)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_25c1eb10268b1d29)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_25c1eb10268b1d29)]
    fn reference_25c1eb10268b1d29(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_25c1eb10268b1d29"
        );
        std::hint::black_box(result)
    }
    fn setup_native_72d650bdbf3444a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_72D650BDBF3444A9,
        GROUP_NAME,
        "count_pcre_fennec_d_d_ab_72d650bdbf3444a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_72d650bdbf3444a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_72d650bdbf3444a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_72d650bdbf3444a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_72d650bdbf3444a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_72d650bdbf3444a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_72d650bdbf3444a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_72d650bdbf3444a9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_72d650bdbf3444a9)]
    #[bench::space_run(args = (8usize), setup = setup_native_72d650bdbf3444a9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_72d650bdbf3444a9)]
    #[bench::alternating(args = (10usize), setup = setup_native_72d650bdbf3444a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_72d650bdbf3444a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_72d650bdbf3444a9)]
    fn native_72d650bdbf3444a9(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_72d650bdbf3444a9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_72d650bdbf3444a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_72D650BDBF3444A9,
        GROUP_NAME,
        "count_rust_fennec_d_d_ab_72d650bdbf3444a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_72d650bdbf3444a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_72d650bdbf3444a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_72d650bdbf3444a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_72d650bdbf3444a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_72d650bdbf3444a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_72d650bdbf3444a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_72d650bdbf3444a9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_72d650bdbf3444a9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_72d650bdbf3444a9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_72d650bdbf3444a9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_72d650bdbf3444a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_72d650bdbf3444a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_72d650bdbf3444a9)]
    fn rust_72d650bdbf3444a9(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_72d650bdbf3444a9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_72d650bdbf3444a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_72D650BDBF3444A9,
        GROUP_NAME,
        "count_rust_fennec_d_d_ab_72d650bdbf3444a9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_72d650bdbf3444a9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_72d650bdbf3444a9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_72d650bdbf3444a9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_72d650bdbf3444a9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_72d650bdbf3444a9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_72d650bdbf3444a9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_72d650bdbf3444a9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_72d650bdbf3444a9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_72d650bdbf3444a9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_72d650bdbf3444a9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_72d650bdbf3444a9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_72d650bdbf3444a9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_72d650bdbf3444a9)]
    fn reference_72d650bdbf3444a9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_72d650bdbf3444a9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0397a845efb6acb6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0397A845EFB6ACB6,
        GROUP_NAME,
        "count_pcre_browserng_d_d_d_0397a845efb6acb6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0397a845efb6acb6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0397a845efb6acb6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0397a845efb6acb6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0397a845efb6acb6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0397a845efb6acb6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0397a845efb6acb6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0397a845efb6acb6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0397a845efb6acb6)]
    #[bench::space_run(args = (8usize), setup = setup_native_0397a845efb6acb6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0397a845efb6acb6)]
    #[bench::alternating(args = (10usize), setup = setup_native_0397a845efb6acb6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0397a845efb6acb6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0397a845efb6acb6)]
    fn native_0397a845efb6acb6(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0397a845efb6acb6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0397a845efb6acb6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0397A845EFB6ACB6,
        GROUP_NAME,
        "count_rust_browserng_d_d_d_0397a845efb6acb6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0397a845efb6acb6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0397a845efb6acb6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0397a845efb6acb6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0397a845efb6acb6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0397a845efb6acb6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0397a845efb6acb6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0397a845efb6acb6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0397a845efb6acb6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0397a845efb6acb6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0397a845efb6acb6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0397a845efb6acb6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0397a845efb6acb6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0397a845efb6acb6)]
    fn rust_0397a845efb6acb6(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0397a845efb6acb6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0397a845efb6acb6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0397A845EFB6ACB6,
        GROUP_NAME,
        "count_rust_browserng_d_d_d_0397a845efb6acb6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0397a845efb6acb6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0397a845efb6acb6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0397a845efb6acb6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0397a845efb6acb6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0397a845efb6acb6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0397a845efb6acb6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0397a845efb6acb6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0397a845efb6acb6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0397a845efb6acb6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0397a845efb6acb6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0397a845efb6acb6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0397a845efb6acb6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0397a845efb6acb6)]
    fn reference_0397a845efb6acb6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0397a845efb6acb6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_14e830d72fbe35d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_14E830D72FBE35D1,
        GROUP_NAME,
        "count_pcre_nokiabrowser_d_d_d_14e830d72fbe35d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_14e830d72fbe35d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_14e830d72fbe35d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_14e830d72fbe35d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_14e830d72fbe35d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_14e830d72fbe35d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_14e830d72fbe35d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_14e830d72fbe35d1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_14e830d72fbe35d1)]
    #[bench::space_run(args = (8usize), setup = setup_native_14e830d72fbe35d1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_14e830d72fbe35d1)]
    #[bench::alternating(args = (10usize), setup = setup_native_14e830d72fbe35d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_14e830d72fbe35d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_14e830d72fbe35d1)]
    fn native_14e830d72fbe35d1(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_14e830d72fbe35d1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_14e830d72fbe35d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_14E830D72FBE35D1,
        GROUP_NAME,
        "count_rust_nokiabrowser_d_d_d_14e830d72fbe35d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_14e830d72fbe35d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_14e830d72fbe35d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_14e830d72fbe35d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_14e830d72fbe35d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_14e830d72fbe35d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_14e830d72fbe35d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_14e830d72fbe35d1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_14e830d72fbe35d1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_14e830d72fbe35d1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_14e830d72fbe35d1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_14e830d72fbe35d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_14e830d72fbe35d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_14e830d72fbe35d1)]
    fn rust_14e830d72fbe35d1(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_14e830d72fbe35d1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_14e830d72fbe35d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_14E830D72FBE35D1,
        GROUP_NAME,
        "count_rust_nokiabrowser_d_d_d_14e830d72fbe35d1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_14e830d72fbe35d1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_14e830d72fbe35d1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_14e830d72fbe35d1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_14e830d72fbe35d1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_14e830d72fbe35d1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_14e830d72fbe35d1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_14e830d72fbe35d1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_14e830d72fbe35d1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_14e830d72fbe35d1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_14e830d72fbe35d1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_14e830d72fbe35d1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_14e830d72fbe35d1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_14e830d72fbe35d1)]
    fn reference_14e830d72fbe35d1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_14e830d72fbe35d1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e7b34795726a7fc3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E7B34795726A7FC3,
        GROUP_NAME,
        "count_pcre_snowshoe_d_d_d_e7b34795726a7fc3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e7b34795726a7fc3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e7b34795726a7fc3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e7b34795726a7fc3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e7b34795726a7fc3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e7b34795726a7fc3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e7b34795726a7fc3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e7b34795726a7fc3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e7b34795726a7fc3)]
    #[bench::space_run(args = (8usize), setup = setup_native_e7b34795726a7fc3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e7b34795726a7fc3)]
    #[bench::alternating(args = (10usize), setup = setup_native_e7b34795726a7fc3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e7b34795726a7fc3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e7b34795726a7fc3)]
    fn native_e7b34795726a7fc3(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e7b34795726a7fc3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e7b34795726a7fc3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E7B34795726A7FC3,
        GROUP_NAME,
        "count_rust_snowshoe_d_d_d_e7b34795726a7fc3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e7b34795726a7fc3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e7b34795726a7fc3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e7b34795726a7fc3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e7b34795726a7fc3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e7b34795726a7fc3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e7b34795726a7fc3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e7b34795726a7fc3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e7b34795726a7fc3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e7b34795726a7fc3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e7b34795726a7fc3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e7b34795726a7fc3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e7b34795726a7fc3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e7b34795726a7fc3)]
    fn rust_e7b34795726a7fc3(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e7b34795726a7fc3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e7b34795726a7fc3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E7B34795726A7FC3,
        GROUP_NAME,
        "count_rust_snowshoe_d_d_d_e7b34795726a7fc3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e7b34795726a7fc3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e7b34795726a7fc3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e7b34795726a7fc3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e7b34795726a7fc3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e7b34795726a7fc3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e7b34795726a7fc3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e7b34795726a7fc3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e7b34795726a7fc3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e7b34795726a7fc3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e7b34795726a7fc3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e7b34795726a7fc3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e7b34795726a7fc3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e7b34795726a7fc3)]
    fn reference_e7b34795726a7fc3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e7b34795726a7fc3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_957ebf093a568a85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_957EBF093A568A85,
        GROUP_NAME,
        "count_pcre_nokiabrowser_d_d_d_957ebf093a568a85"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_957ebf093a568a85)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_957ebf093a568a85)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_957ebf093a568a85)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_957ebf093a568a85)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_957ebf093a568a85)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_957ebf093a568a85)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_957ebf093a568a85)]
    #[bench::zero_run(args = (7usize), setup = setup_native_957ebf093a568a85)]
    #[bench::space_run(args = (8usize), setup = setup_native_957ebf093a568a85)]
    #[bench::newline_run(args = (9usize), setup = setup_native_957ebf093a568a85)]
    #[bench::alternating(args = (10usize), setup = setup_native_957ebf093a568a85)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_957ebf093a568a85)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_957ebf093a568a85)]
    fn native_957ebf093a568a85(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_957ebf093a568a85"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_957ebf093a568a85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_957EBF093A568A85,
        GROUP_NAME,
        "count_rust_nokiabrowser_d_d_d_957ebf093a568a85"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_957ebf093a568a85)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_957ebf093a568a85)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_957ebf093a568a85)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_957ebf093a568a85)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_957ebf093a568a85)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_957ebf093a568a85)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_957ebf093a568a85)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_957ebf093a568a85)]
    #[bench::space_run(args = (8usize), setup = setup_rust_957ebf093a568a85)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_957ebf093a568a85)]
    #[bench::alternating(args = (10usize), setup = setup_rust_957ebf093a568a85)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_957ebf093a568a85)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_957ebf093a568a85)]
    fn rust_957ebf093a568a85(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_957ebf093a568a85"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_957ebf093a568a85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_957EBF093A568A85,
        GROUP_NAME,
        "count_rust_nokiabrowser_d_d_d_957ebf093a568a85"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_957ebf093a568a85)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_957ebf093a568a85)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_957ebf093a568a85)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_957ebf093a568a85)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_957ebf093a568a85)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_957ebf093a568a85)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_957ebf093a568a85)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_957ebf093a568a85)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_957ebf093a568a85)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_957ebf093a568a85)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_957ebf093a568a85)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_957ebf093a568a85)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_957ebf093a568a85)]
    fn reference_957ebf093a568a85(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_957ebf093a568a85"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e4537ae18dd15223(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E4537AE18DD15223,
        GROUP_NAME,
        "count_pcre_evolution_d_d_d_e4537ae18dd15223"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e4537ae18dd15223)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e4537ae18dd15223)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e4537ae18dd15223)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e4537ae18dd15223)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e4537ae18dd15223)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e4537ae18dd15223)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e4537ae18dd15223)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e4537ae18dd15223)]
    #[bench::space_run(args = (8usize), setup = setup_native_e4537ae18dd15223)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e4537ae18dd15223)]
    #[bench::alternating(args = (10usize), setup = setup_native_e4537ae18dd15223)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e4537ae18dd15223)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e4537ae18dd15223)]
    fn native_e4537ae18dd15223(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e4537ae18dd15223"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e4537ae18dd15223(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E4537AE18DD15223,
        GROUP_NAME,
        "count_rust_evolution_d_d_d_e4537ae18dd15223"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e4537ae18dd15223)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e4537ae18dd15223)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e4537ae18dd15223)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e4537ae18dd15223)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e4537ae18dd15223)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e4537ae18dd15223)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e4537ae18dd15223)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e4537ae18dd15223)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e4537ae18dd15223)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e4537ae18dd15223)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e4537ae18dd15223)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e4537ae18dd15223)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e4537ae18dd15223)]
    fn rust_e4537ae18dd15223(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e4537ae18dd15223"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e4537ae18dd15223(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E4537AE18DD15223,
        GROUP_NAME,
        "count_rust_evolution_d_d_d_e4537ae18dd15223"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e4537ae18dd15223)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e4537ae18dd15223)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e4537ae18dd15223)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e4537ae18dd15223)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e4537ae18dd15223)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e4537ae18dd15223)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e4537ae18dd15223)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e4537ae18dd15223)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e4537ae18dd15223)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e4537ae18dd15223)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e4537ae18dd15223)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e4537ae18dd15223)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e4537ae18dd15223)]
    fn reference_e4537ae18dd15223(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e4537ae18dd15223"
        );
        std::hint::black_box(result)
    }
    fn setup_native_041ae6793fb07946(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_041AE6793FB07946,
        GROUP_NAME,
        "count_pcre_telegram_android_d_d_041ae6793fb07946"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_041ae6793fb07946)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_041ae6793fb07946)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_041ae6793fb07946)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_041ae6793fb07946)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_041ae6793fb07946)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_041ae6793fb07946)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_041ae6793fb07946)]
    #[bench::zero_run(args = (7usize), setup = setup_native_041ae6793fb07946)]
    #[bench::space_run(args = (8usize), setup = setup_native_041ae6793fb07946)]
    #[bench::newline_run(args = (9usize), setup = setup_native_041ae6793fb07946)]
    #[bench::alternating(args = (10usize), setup = setup_native_041ae6793fb07946)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_041ae6793fb07946)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_041ae6793fb07946)]
    fn native_041ae6793fb07946(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_041ae6793fb07946"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_041ae6793fb07946(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_041AE6793FB07946,
        GROUP_NAME,
        "count_rust_telegram_android_d_d_041ae6793fb07946"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_041ae6793fb07946)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_041ae6793fb07946)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_041ae6793fb07946)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_041ae6793fb07946)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_041ae6793fb07946)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_041ae6793fb07946)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_041ae6793fb07946)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_041ae6793fb07946)]
    #[bench::space_run(args = (8usize), setup = setup_rust_041ae6793fb07946)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_041ae6793fb07946)]
    #[bench::alternating(args = (10usize), setup = setup_rust_041ae6793fb07946)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_041ae6793fb07946)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_041ae6793fb07946)]
    fn rust_041ae6793fb07946(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_041ae6793fb07946"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_041ae6793fb07946(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_041AE6793FB07946,
        GROUP_NAME,
        "count_rust_telegram_android_d_d_041ae6793fb07946"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_041ae6793fb07946)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_041ae6793fb07946)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_041ae6793fb07946)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_041ae6793fb07946)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_041ae6793fb07946)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_041ae6793fb07946)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_041ae6793fb07946)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_041ae6793fb07946)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_041ae6793fb07946)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_041ae6793fb07946)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_041ae6793fb07946)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_041ae6793fb07946)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_041ae6793fb07946)]
    fn reference_041ae6793fb07946(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_041ae6793fb07946"
        );
        std::hint::black_box(result)
    }
    fn setup_native_065578ee80c7ec13(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_065578EE80C7EC13,
        GROUP_NAME,
        "count_pcre_line_d_d_d_065578ee80c7ec13"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_065578ee80c7ec13)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_065578ee80c7ec13)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_065578ee80c7ec13)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_065578ee80c7ec13)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_065578ee80c7ec13)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_065578ee80c7ec13)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_065578ee80c7ec13)]
    #[bench::zero_run(args = (7usize), setup = setup_native_065578ee80c7ec13)]
    #[bench::space_run(args = (8usize), setup = setup_native_065578ee80c7ec13)]
    #[bench::newline_run(args = (9usize), setup = setup_native_065578ee80c7ec13)]
    #[bench::alternating(args = (10usize), setup = setup_native_065578ee80c7ec13)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_065578ee80c7ec13)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_065578ee80c7ec13)]
    fn native_065578ee80c7ec13(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_065578ee80c7ec13"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_065578ee80c7ec13(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_065578EE80C7EC13,
        GROUP_NAME,
        "count_rust_line_d_d_d_065578ee80c7ec13"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_065578ee80c7ec13)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_065578ee80c7ec13)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_065578ee80c7ec13)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_065578ee80c7ec13)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_065578ee80c7ec13)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_065578ee80c7ec13)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_065578ee80c7ec13)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_065578ee80c7ec13)]
    #[bench::space_run(args = (8usize), setup = setup_rust_065578ee80c7ec13)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_065578ee80c7ec13)]
    #[bench::alternating(args = (10usize), setup = setup_rust_065578ee80c7ec13)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_065578ee80c7ec13)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_065578ee80c7ec13)]
    fn rust_065578ee80c7ec13(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_065578ee80c7ec13"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_065578ee80c7ec13(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_065578EE80C7EC13,
        GROUP_NAME,
        "count_rust_line_d_d_d_065578ee80c7ec13"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_065578ee80c7ec13)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_065578ee80c7ec13)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_065578ee80c7ec13)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_065578ee80c7ec13)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_065578ee80c7ec13)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_065578ee80c7ec13)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_065578ee80c7ec13)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_065578ee80c7ec13)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_065578ee80c7ec13)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_065578ee80c7ec13)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_065578ee80c7ec13)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_065578ee80c7ec13)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_065578ee80c7ec13)]
    fn reference_065578ee80c7ec13(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_065578ee80c7ec13"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0cebdab7a6141030(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0CEBDAB7A6141030,
        GROUP_NAME,
        "count_pcre_likewise_d_d_d_0cebdab7a6141030"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0cebdab7a6141030)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0cebdab7a6141030)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0cebdab7a6141030)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0cebdab7a6141030)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0cebdab7a6141030)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0cebdab7a6141030)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0cebdab7a6141030)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0cebdab7a6141030)]
    #[bench::space_run(args = (8usize), setup = setup_native_0cebdab7a6141030)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0cebdab7a6141030)]
    #[bench::alternating(args = (10usize), setup = setup_native_0cebdab7a6141030)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0cebdab7a6141030)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0cebdab7a6141030)]
    fn native_0cebdab7a6141030(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0cebdab7a6141030"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0cebdab7a6141030(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0CEBDAB7A6141030,
        GROUP_NAME,
        "count_rust_likewise_d_d_d_0cebdab7a6141030"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0cebdab7a6141030)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0cebdab7a6141030)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0cebdab7a6141030)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0cebdab7a6141030)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0cebdab7a6141030)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0cebdab7a6141030)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0cebdab7a6141030)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0cebdab7a6141030)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0cebdab7a6141030)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0cebdab7a6141030)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0cebdab7a6141030)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0cebdab7a6141030)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0cebdab7a6141030)]
    fn rust_0cebdab7a6141030(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0cebdab7a6141030"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0cebdab7a6141030(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0CEBDAB7A6141030,
        GROUP_NAME,
        "count_rust_likewise_d_d_d_0cebdab7a6141030"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0cebdab7a6141030)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0cebdab7a6141030)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0cebdab7a6141030)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0cebdab7a6141030)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0cebdab7a6141030)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0cebdab7a6141030)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0cebdab7a6141030)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0cebdab7a6141030)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0cebdab7a6141030)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0cebdab7a6141030)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0cebdab7a6141030)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0cebdab7a6141030)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0cebdab7a6141030)]
    fn reference_0cebdab7a6141030(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0cebdab7a6141030"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0e09c5bd7599580c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0E09C5BD7599580C,
        GROUP_NAME,
        "count_pcre_navigator_d_d_d_0e09c5bd7599580c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0e09c5bd7599580c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0e09c5bd7599580c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0e09c5bd7599580c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0e09c5bd7599580c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0e09c5bd7599580c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0e09c5bd7599580c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0e09c5bd7599580c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0e09c5bd7599580c)]
    #[bench::space_run(args = (8usize), setup = setup_native_0e09c5bd7599580c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0e09c5bd7599580c)]
    #[bench::alternating(args = (10usize), setup = setup_native_0e09c5bd7599580c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0e09c5bd7599580c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0e09c5bd7599580c)]
    fn native_0e09c5bd7599580c(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0e09c5bd7599580c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0e09c5bd7599580c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0E09C5BD7599580C,
        GROUP_NAME,
        "count_rust_navigator_d_d_d_0e09c5bd7599580c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0e09c5bd7599580c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0e09c5bd7599580c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0e09c5bd7599580c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0e09c5bd7599580c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0e09c5bd7599580c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0e09c5bd7599580c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0e09c5bd7599580c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0e09c5bd7599580c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0e09c5bd7599580c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0e09c5bd7599580c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0e09c5bd7599580c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0e09c5bd7599580c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0e09c5bd7599580c)]
    fn rust_0e09c5bd7599580c(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0e09c5bd7599580c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0e09c5bd7599580c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0E09C5BD7599580C,
        GROUP_NAME,
        "count_rust_navigator_d_d_d_0e09c5bd7599580c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0e09c5bd7599580c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0e09c5bd7599580c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0e09c5bd7599580c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0e09c5bd7599580c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0e09c5bd7599580c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0e09c5bd7599580c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0e09c5bd7599580c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0e09c5bd7599580c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0e09c5bd7599580c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0e09c5bd7599580c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0e09c5bd7599580c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0e09c5bd7599580c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0e09c5bd7599580c)]
    fn reference_0e09c5bd7599580c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0e09c5bd7599580c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_11b4ce40001b61b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_11B4CE40001B61B2,
        GROUP_NAME,
        "count_pcre_chromeframe_d_d_d_11b4ce40001b61b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_11b4ce40001b61b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_11b4ce40001b61b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_11b4ce40001b61b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_11b4ce40001b61b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_11b4ce40001b61b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_11b4ce40001b61b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_11b4ce40001b61b2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_11b4ce40001b61b2)]
    #[bench::space_run(args = (8usize), setup = setup_native_11b4ce40001b61b2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_11b4ce40001b61b2)]
    #[bench::alternating(args = (10usize), setup = setup_native_11b4ce40001b61b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_11b4ce40001b61b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_11b4ce40001b61b2)]
    fn native_11b4ce40001b61b2(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_11b4ce40001b61b2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_11b4ce40001b61b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_11B4CE40001B61B2,
        GROUP_NAME,
        "count_rust_chromeframe_d_d_d_11b4ce40001b61b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_11b4ce40001b61b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_11b4ce40001b61b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_11b4ce40001b61b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_11b4ce40001b61b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_11b4ce40001b61b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_11b4ce40001b61b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_11b4ce40001b61b2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_11b4ce40001b61b2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_11b4ce40001b61b2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_11b4ce40001b61b2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_11b4ce40001b61b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_11b4ce40001b61b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_11b4ce40001b61b2)]
    fn rust_11b4ce40001b61b2(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_11b4ce40001b61b2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_11b4ce40001b61b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_11B4CE40001B61B2,
        GROUP_NAME,
        "count_rust_chromeframe_d_d_d_11b4ce40001b61b2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_11b4ce40001b61b2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_11b4ce40001b61b2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_11b4ce40001b61b2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_11b4ce40001b61b2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_11b4ce40001b61b2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_11b4ce40001b61b2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_11b4ce40001b61b2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_11b4ce40001b61b2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_11b4ce40001b61b2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_11b4ce40001b61b2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_11b4ce40001b61b2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_11b4ce40001b61b2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_11b4ce40001b61b2)]
    fn reference_11b4ce40001b61b2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_11b4ce40001b61b2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_15d781bc7b827cda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_15D781BC7B827CDA,
        GROUP_NAME,
        "count_pcre_adobecep_d_d_d_15d781bc7b827cda"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_15d781bc7b827cda)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_15d781bc7b827cda)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_15d781bc7b827cda)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_15d781bc7b827cda)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_15d781bc7b827cda)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_15d781bc7b827cda)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_15d781bc7b827cda)]
    #[bench::zero_run(args = (7usize), setup = setup_native_15d781bc7b827cda)]
    #[bench::space_run(args = (8usize), setup = setup_native_15d781bc7b827cda)]
    #[bench::newline_run(args = (9usize), setup = setup_native_15d781bc7b827cda)]
    #[bench::alternating(args = (10usize), setup = setup_native_15d781bc7b827cda)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_15d781bc7b827cda)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_15d781bc7b827cda)]
    fn native_15d781bc7b827cda(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_15d781bc7b827cda"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_15d781bc7b827cda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_15D781BC7B827CDA,
        GROUP_NAME,
        "count_rust_adobecep_d_d_d_15d781bc7b827cda"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_15d781bc7b827cda)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_15d781bc7b827cda)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_15d781bc7b827cda)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_15d781bc7b827cda)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_15d781bc7b827cda)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_15d781bc7b827cda)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_15d781bc7b827cda)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_15d781bc7b827cda)]
    #[bench::space_run(args = (8usize), setup = setup_rust_15d781bc7b827cda)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_15d781bc7b827cda)]
    #[bench::alternating(args = (10usize), setup = setup_rust_15d781bc7b827cda)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_15d781bc7b827cda)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_15d781bc7b827cda)]
    fn rust_15d781bc7b827cda(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_15d781bc7b827cda"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_15d781bc7b827cda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_15D781BC7B827CDA,
        GROUP_NAME,
        "count_rust_adobecep_d_d_d_15d781bc7b827cda"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_15d781bc7b827cda)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_15d781bc7b827cda)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_15d781bc7b827cda)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_15d781bc7b827cda)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_15d781bc7b827cda)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_15d781bc7b827cda)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_15d781bc7b827cda)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_15d781bc7b827cda)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_15d781bc7b827cda)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_15d781bc7b827cda)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_15d781bc7b827cda)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_15d781bc7b827cda)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_15d781bc7b827cda)]
    fn reference_15d781bc7b827cda(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_15d781bc7b827cda"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1aa82acf4618a46a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1AA82ACF4618A46A,
        GROUP_NAME,
        "count_pcre_omi_d_d_d_1aa82acf4618a46a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1aa82acf4618a46a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1aa82acf4618a46a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1aa82acf4618a46a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1aa82acf4618a46a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1aa82acf4618a46a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1aa82acf4618a46a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1aa82acf4618a46a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1aa82acf4618a46a)]
    #[bench::space_run(args = (8usize), setup = setup_native_1aa82acf4618a46a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1aa82acf4618a46a)]
    #[bench::alternating(args = (10usize), setup = setup_native_1aa82acf4618a46a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1aa82acf4618a46a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1aa82acf4618a46a)]
    fn native_1aa82acf4618a46a(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1aa82acf4618a46a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1aa82acf4618a46a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1AA82ACF4618A46A,
        GROUP_NAME,
        "count_rust_omi_d_d_d_1aa82acf4618a46a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1aa82acf4618a46a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1aa82acf4618a46a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1aa82acf4618a46a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1aa82acf4618a46a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1aa82acf4618a46a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1aa82acf4618a46a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1aa82acf4618a46a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1aa82acf4618a46a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1aa82acf4618a46a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1aa82acf4618a46a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1aa82acf4618a46a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1aa82acf4618a46a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1aa82acf4618a46a)]
    fn rust_1aa82acf4618a46a(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1aa82acf4618a46a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1aa82acf4618a46a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1AA82ACF4618A46A,
        GROUP_NAME,
        "count_rust_omi_d_d_d_1aa82acf4618a46a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1aa82acf4618a46a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1aa82acf4618a46a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1aa82acf4618a46a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1aa82acf4618a46a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1aa82acf4618a46a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1aa82acf4618a46a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1aa82acf4618a46a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1aa82acf4618a46a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1aa82acf4618a46a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1aa82acf4618a46a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1aa82acf4618a46a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1aa82acf4618a46a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1aa82acf4618a46a)]
    fn reference_1aa82acf4618a46a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1aa82acf4618a46a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_209a20ad9d043058(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_209A20AD9D043058,
        GROUP_NAME,
        "count_pcre_quicktime_d_d_d_209a20ad9d043058"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_209a20ad9d043058)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_209a20ad9d043058)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_209a20ad9d043058)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_209a20ad9d043058)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_209a20ad9d043058)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_209a20ad9d043058)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_209a20ad9d043058)]
    #[bench::zero_run(args = (7usize), setup = setup_native_209a20ad9d043058)]
    #[bench::space_run(args = (8usize), setup = setup_native_209a20ad9d043058)]
    #[bench::newline_run(args = (9usize), setup = setup_native_209a20ad9d043058)]
    #[bench::alternating(args = (10usize), setup = setup_native_209a20ad9d043058)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_209a20ad9d043058)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_209a20ad9d043058)]
    fn native_209a20ad9d043058(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_209a20ad9d043058"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_209a20ad9d043058(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_209A20AD9D043058,
        GROUP_NAME,
        "count_rust_quicktime_d_d_d_209a20ad9d043058"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_209a20ad9d043058)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_209a20ad9d043058)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_209a20ad9d043058)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_209a20ad9d043058)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_209a20ad9d043058)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_209a20ad9d043058)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_209a20ad9d043058)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_209a20ad9d043058)]
    #[bench::space_run(args = (8usize), setup = setup_rust_209a20ad9d043058)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_209a20ad9d043058)]
    #[bench::alternating(args = (10usize), setup = setup_rust_209a20ad9d043058)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_209a20ad9d043058)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_209a20ad9d043058)]
    fn rust_209a20ad9d043058(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_209a20ad9d043058"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_209a20ad9d043058(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_209A20AD9D043058,
        GROUP_NAME,
        "count_rust_quicktime_d_d_d_209a20ad9d043058"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_209a20ad9d043058)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_209a20ad9d043058)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_209a20ad9d043058)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_209a20ad9d043058)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_209a20ad9d043058)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_209a20ad9d043058)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_209a20ad9d043058)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_209a20ad9d043058)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_209a20ad9d043058)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_209a20ad9d043058)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_209a20ad9d043058)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_209a20ad9d043058)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_209a20ad9d043058)]
    fn reference_209a20ad9d043058(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_209a20ad9d043058"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2360737936e2de20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2360737936E2DE20,
        GROUP_NAME,
        "count_pcre_herring_d_d_d_2360737936e2de20"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2360737936e2de20)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2360737936e2de20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2360737936e2de20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2360737936e2de20)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2360737936e2de20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2360737936e2de20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2360737936e2de20)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2360737936e2de20)]
    #[bench::space_run(args = (8usize), setup = setup_native_2360737936e2de20)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2360737936e2de20)]
    #[bench::alternating(args = (10usize), setup = setup_native_2360737936e2de20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2360737936e2de20)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2360737936e2de20)]
    fn native_2360737936e2de20(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2360737936e2de20"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2360737936e2de20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2360737936E2DE20,
        GROUP_NAME,
        "count_rust_herring_d_d_d_2360737936e2de20"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2360737936e2de20)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2360737936e2de20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2360737936e2de20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2360737936e2de20)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2360737936e2de20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2360737936e2de20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2360737936e2de20)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2360737936e2de20)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2360737936e2de20)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2360737936e2de20)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2360737936e2de20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2360737936e2de20)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2360737936e2de20)]
    fn rust_2360737936e2de20(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2360737936e2de20"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2360737936e2de20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2360737936E2DE20,
        GROUP_NAME,
        "count_rust_herring_d_d_d_2360737936e2de20"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2360737936e2de20)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2360737936e2de20)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2360737936e2de20)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2360737936e2de20)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2360737936e2de20)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2360737936e2de20)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2360737936e2de20)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2360737936e2de20)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2360737936e2de20)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2360737936e2de20)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2360737936e2de20)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2360737936e2de20)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2360737936e2de20)]
    fn reference_2360737936e2de20(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2360737936e2de20"
        );
        std::hint::black_box(result)
    }
    fn setup_native_249b5ef1d5b4c7db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_249B5EF1D5B4C7DB,
        GROUP_NAME,
        "count_pcre_konqueror_d_d_d_249b5ef1d5b4c7db"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_249b5ef1d5b4c7db)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_249b5ef1d5b4c7db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_249b5ef1d5b4c7db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_249b5ef1d5b4c7db)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_249b5ef1d5b4c7db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_249b5ef1d5b4c7db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_249b5ef1d5b4c7db)]
    #[bench::zero_run(args = (7usize), setup = setup_native_249b5ef1d5b4c7db)]
    #[bench::space_run(args = (8usize), setup = setup_native_249b5ef1d5b4c7db)]
    #[bench::newline_run(args = (9usize), setup = setup_native_249b5ef1d5b4c7db)]
    #[bench::alternating(args = (10usize), setup = setup_native_249b5ef1d5b4c7db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_249b5ef1d5b4c7db)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_249b5ef1d5b4c7db)]
    fn native_249b5ef1d5b4c7db(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_249b5ef1d5b4c7db"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_249b5ef1d5b4c7db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_249B5EF1D5B4C7DB,
        GROUP_NAME,
        "count_rust_konqueror_d_d_d_249b5ef1d5b4c7db"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_249b5ef1d5b4c7db)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_249b5ef1d5b4c7db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_249b5ef1d5b4c7db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_249b5ef1d5b4c7db)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_249b5ef1d5b4c7db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_249b5ef1d5b4c7db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_249b5ef1d5b4c7db)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_249b5ef1d5b4c7db)]
    #[bench::space_run(args = (8usize), setup = setup_rust_249b5ef1d5b4c7db)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_249b5ef1d5b4c7db)]
    #[bench::alternating(args = (10usize), setup = setup_rust_249b5ef1d5b4c7db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_249b5ef1d5b4c7db)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_249b5ef1d5b4c7db)]
    fn rust_249b5ef1d5b4c7db(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_249b5ef1d5b4c7db"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_249b5ef1d5b4c7db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_249B5EF1D5B4C7DB,
        GROUP_NAME,
        "count_rust_konqueror_d_d_d_249b5ef1d5b4c7db"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_249b5ef1d5b4c7db)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_249b5ef1d5b4c7db)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_249b5ef1d5b4c7db)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_249b5ef1d5b4c7db)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_249b5ef1d5b4c7db)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_249b5ef1d5b4c7db)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_249b5ef1d5b4c7db)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_249b5ef1d5b4c7db)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_249b5ef1d5b4c7db)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_249b5ef1d5b4c7db)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_249b5ef1d5b4c7db)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_249b5ef1d5b4c7db)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_249b5ef1d5b4c7db)]
    fn reference_249b5ef1d5b4c7db(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_249b5ef1d5b4c7db"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2856778635f99480(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2856778635F99480,
        GROUP_NAME,
        "count_pcre_bacaberita_app_d_d_2856778635f99480"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2856778635f99480)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2856778635f99480)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2856778635f99480)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2856778635f99480)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2856778635f99480)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2856778635f99480)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2856778635f99480)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2856778635f99480)]
    #[bench::space_run(args = (8usize), setup = setup_native_2856778635f99480)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2856778635f99480)]
    #[bench::alternating(args = (10usize), setup = setup_native_2856778635f99480)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2856778635f99480)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2856778635f99480)]
    fn native_2856778635f99480(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2856778635f99480"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2856778635f99480(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2856778635F99480,
        GROUP_NAME,
        "count_rust_bacaberita_app_d_d_2856778635f99480"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2856778635f99480)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2856778635f99480)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2856778635f99480)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2856778635f99480)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2856778635f99480)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2856778635f99480)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2856778635f99480)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2856778635f99480)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2856778635f99480)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2856778635f99480)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2856778635f99480)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2856778635f99480)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2856778635f99480)]
    fn rust_2856778635f99480(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2856778635f99480"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2856778635f99480(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2856778635F99480,
        GROUP_NAME,
        "count_rust_bacaberita_app_d_d_2856778635f99480"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2856778635f99480)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2856778635f99480)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2856778635f99480)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2856778635f99480)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2856778635f99480)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2856778635f99480)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2856778635f99480)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2856778635f99480)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2856778635f99480)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2856778635f99480)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2856778635f99480)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2856778635f99480)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2856778635f99480)]
    fn reference_2856778635f99480(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2856778635f99480"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2f800a6abb577ca8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2F800A6ABB577CA8,
        GROUP_NAME,
        "count_pcre_rockmelt_d_d_d_2f800a6abb577ca8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2f800a6abb577ca8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2f800a6abb577ca8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2f800a6abb577ca8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2f800a6abb577ca8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2f800a6abb577ca8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2f800a6abb577ca8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2f800a6abb577ca8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2f800a6abb577ca8)]
    #[bench::space_run(args = (8usize), setup = setup_native_2f800a6abb577ca8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2f800a6abb577ca8)]
    #[bench::alternating(args = (10usize), setup = setup_native_2f800a6abb577ca8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2f800a6abb577ca8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2f800a6abb577ca8)]
    fn native_2f800a6abb577ca8(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2f800a6abb577ca8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2f800a6abb577ca8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2F800A6ABB577CA8,
        GROUP_NAME,
        "count_rust_rockmelt_d_d_d_2f800a6abb577ca8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2f800a6abb577ca8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2f800a6abb577ca8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2f800a6abb577ca8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2f800a6abb577ca8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2f800a6abb577ca8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2f800a6abb577ca8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2f800a6abb577ca8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2f800a6abb577ca8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2f800a6abb577ca8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2f800a6abb577ca8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2f800a6abb577ca8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2f800a6abb577ca8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2f800a6abb577ca8)]
    fn rust_2f800a6abb577ca8(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2f800a6abb577ca8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f800a6abb577ca8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F800A6ABB577CA8,
        GROUP_NAME,
        "count_rust_rockmelt_d_d_d_2f800a6abb577ca8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f800a6abb577ca8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f800a6abb577ca8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f800a6abb577ca8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f800a6abb577ca8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f800a6abb577ca8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f800a6abb577ca8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f800a6abb577ca8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f800a6abb577ca8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f800a6abb577ca8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f800a6abb577ca8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f800a6abb577ca8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f800a6abb577ca8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f800a6abb577ca8)]
    fn reference_2f800a6abb577ca8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f800a6abb577ca8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3079e90811027d46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3079E90811027D46,
        GROUP_NAME,
        "count_pcre_arcgis_explorer_d_d_3079e90811027d46"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3079e90811027d46)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3079e90811027d46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3079e90811027d46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3079e90811027d46)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3079e90811027d46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3079e90811027d46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3079e90811027d46)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3079e90811027d46)]
    #[bench::space_run(args = (8usize), setup = setup_native_3079e90811027d46)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3079e90811027d46)]
    #[bench::alternating(args = (10usize), setup = setup_native_3079e90811027d46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3079e90811027d46)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3079e90811027d46)]
    fn native_3079e90811027d46(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3079e90811027d46"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3079e90811027d46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3079E90811027D46,
        GROUP_NAME,
        "count_rust_arcgis_explorer_d_d_3079e90811027d46"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3079e90811027d46)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3079e90811027d46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3079e90811027d46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3079e90811027d46)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3079e90811027d46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3079e90811027d46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3079e90811027d46)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3079e90811027d46)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3079e90811027d46)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3079e90811027d46)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3079e90811027d46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3079e90811027d46)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3079e90811027d46)]
    fn rust_3079e90811027d46(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3079e90811027d46"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3079e90811027d46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3079E90811027D46,
        GROUP_NAME,
        "count_rust_arcgis_explorer_d_d_3079e90811027d46"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3079e90811027d46)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3079e90811027d46)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3079e90811027d46)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3079e90811027d46)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3079e90811027d46)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3079e90811027d46)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3079e90811027d46)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3079e90811027d46)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3079e90811027d46)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3079e90811027d46)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3079e90811027d46)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3079e90811027d46)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3079e90811027d46)]
    fn reference_3079e90811027d46(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3079e90811027d46"
        );
        std::hint::black_box(result)
    }
    fn setup_native_375e041c5838cd42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_375E041C5838CD42,
        GROUP_NAME,
        "count_pcre_openwave_d_d_d_375e041c5838cd42"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_375e041c5838cd42)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_375e041c5838cd42)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_375e041c5838cd42)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_375e041c5838cd42)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_375e041c5838cd42)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_375e041c5838cd42)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_375e041c5838cd42)]
    #[bench::zero_run(args = (7usize), setup = setup_native_375e041c5838cd42)]
    #[bench::space_run(args = (8usize), setup = setup_native_375e041c5838cd42)]
    #[bench::newline_run(args = (9usize), setup = setup_native_375e041c5838cd42)]
    #[bench::alternating(args = (10usize), setup = setup_native_375e041c5838cd42)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_375e041c5838cd42)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_375e041c5838cd42)]
    fn native_375e041c5838cd42(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_375e041c5838cd42"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_375e041c5838cd42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_375E041C5838CD42,
        GROUP_NAME,
        "count_rust_openwave_d_d_d_375e041c5838cd42"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_375e041c5838cd42)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_375e041c5838cd42)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_375e041c5838cd42)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_375e041c5838cd42)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_375e041c5838cd42)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_375e041c5838cd42)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_375e041c5838cd42)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_375e041c5838cd42)]
    #[bench::space_run(args = (8usize), setup = setup_rust_375e041c5838cd42)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_375e041c5838cd42)]
    #[bench::alternating(args = (10usize), setup = setup_rust_375e041c5838cd42)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_375e041c5838cd42)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_375e041c5838cd42)]
    fn rust_375e041c5838cd42(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_375e041c5838cd42"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_375e041c5838cd42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_375E041C5838CD42,
        GROUP_NAME,
        "count_rust_openwave_d_d_d_375e041c5838cd42"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_375e041c5838cd42)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_375e041c5838cd42)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_375e041c5838cd42)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_375e041c5838cd42)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_375e041c5838cd42)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_375e041c5838cd42)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_375e041c5838cd42)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_375e041c5838cd42)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_375e041c5838cd42)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_375e041c5838cd42)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_375e041c5838cd42)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_375e041c5838cd42)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_375e041c5838cd42)]
    fn reference_375e041c5838cd42(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_375e041c5838cd42"
        );
        std::hint::black_box(result)
    }
    fn setup_native_38fa5f9af1a0a5ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_38FA5F9AF1A0A5ED,
        GROUP_NAME,
        "count_pcre_wolvic_d_d_d_38fa5f9af1a0a5ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_38fa5f9af1a0a5ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_38fa5f9af1a0a5ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_38fa5f9af1a0a5ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_38fa5f9af1a0a5ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_38fa5f9af1a0a5ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_38fa5f9af1a0a5ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_38fa5f9af1a0a5ed)]
    #[bench::zero_run(args = (7usize), setup = setup_native_38fa5f9af1a0a5ed)]
    #[bench::space_run(args = (8usize), setup = setup_native_38fa5f9af1a0a5ed)]
    #[bench::newline_run(args = (9usize), setup = setup_native_38fa5f9af1a0a5ed)]
    #[bench::alternating(args = (10usize), setup = setup_native_38fa5f9af1a0a5ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_38fa5f9af1a0a5ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_38fa5f9af1a0a5ed)]
    fn native_38fa5f9af1a0a5ed(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_38fa5f9af1a0a5ed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_38fa5f9af1a0a5ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_38FA5F9AF1A0A5ED,
        GROUP_NAME,
        "count_rust_wolvic_d_d_d_38fa5f9af1a0a5ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_38fa5f9af1a0a5ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_38fa5f9af1a0a5ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_38fa5f9af1a0a5ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_38fa5f9af1a0a5ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_38fa5f9af1a0a5ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_38fa5f9af1a0a5ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_38fa5f9af1a0a5ed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_38fa5f9af1a0a5ed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_38fa5f9af1a0a5ed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_38fa5f9af1a0a5ed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_38fa5f9af1a0a5ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_38fa5f9af1a0a5ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_38fa5f9af1a0a5ed)]
    fn rust_38fa5f9af1a0a5ed(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_38fa5f9af1a0a5ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_38fa5f9af1a0a5ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_38FA5F9AF1A0A5ED,
        GROUP_NAME,
        "count_rust_wolvic_d_d_d_38fa5f9af1a0a5ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_38fa5f9af1a0a5ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_38fa5f9af1a0a5ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_38fa5f9af1a0a5ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_38fa5f9af1a0a5ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_38fa5f9af1a0a5ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_38fa5f9af1a0a5ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_38fa5f9af1a0a5ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_38fa5f9af1a0a5ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_38fa5f9af1a0a5ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_38fa5f9af1a0a5ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_38fa5f9af1a0a5ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_38fa5f9af1a0a5ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_38fa5f9af1a0a5ed)]
    fn reference_38fa5f9af1a0a5ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_38fa5f9af1a0a5ed"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3a8b592d43b64318(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3A8B592D43B64318,
        GROUP_NAME,
        "count_pcre_minio_go_v_d_3a8b592d43b64318"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3a8b592d43b64318)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3a8b592d43b64318)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3a8b592d43b64318)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3a8b592d43b64318)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3a8b592d43b64318)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3a8b592d43b64318)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3a8b592d43b64318)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3a8b592d43b64318)]
    #[bench::space_run(args = (8usize), setup = setup_native_3a8b592d43b64318)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3a8b592d43b64318)]
    #[bench::alternating(args = (10usize), setup = setup_native_3a8b592d43b64318)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3a8b592d43b64318)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3a8b592d43b64318)]
    fn native_3a8b592d43b64318(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3a8b592d43b64318"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3a8b592d43b64318(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3A8B592D43B64318,
        GROUP_NAME,
        "count_rust_minio_go_v_d_3a8b592d43b64318"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3a8b592d43b64318)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3a8b592d43b64318)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3a8b592d43b64318)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3a8b592d43b64318)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3a8b592d43b64318)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3a8b592d43b64318)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3a8b592d43b64318)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3a8b592d43b64318)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3a8b592d43b64318)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3a8b592d43b64318)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3a8b592d43b64318)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3a8b592d43b64318)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3a8b592d43b64318)]
    fn rust_3a8b592d43b64318(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3a8b592d43b64318"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3a8b592d43b64318(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3A8B592D43B64318,
        GROUP_NAME,
        "count_rust_minio_go_v_d_3a8b592d43b64318"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3a8b592d43b64318)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3a8b592d43b64318)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3a8b592d43b64318)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3a8b592d43b64318)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3a8b592d43b64318)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3a8b592d43b64318)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3a8b592d43b64318)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3a8b592d43b64318)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3a8b592d43b64318)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3a8b592d43b64318)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3a8b592d43b64318)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3a8b592d43b64318)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3a8b592d43b64318)]
    fn reference_3a8b592d43b64318(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3a8b592d43b64318"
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
                criterion::BenchmarkId::new(NATIVE_DDDD9B146EBC36AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dddd9b146ebc36ab(regime);
                    bencher.iter(|| native_dddd9b146ebc36ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DDDD9B146EBC36AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dddd9b146ebc36ab(regime);
                    bencher.iter(|| rust_dddd9b146ebc36ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DDDD9B146EBC36AB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dddd9b146ebc36ab(regime);
                    bencher.iter(|| reference_dddd9b146ebc36ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E22D30AE3918BCF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e22d30ae3918bcf6(regime);
                    bencher.iter(|| native_e22d30ae3918bcf6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E22D30AE3918BCF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e22d30ae3918bcf6(regime);
                    bencher.iter(|| rust_e22d30ae3918bcf6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E22D30AE3918BCF6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e22d30ae3918bcf6(regime);
                    bencher.iter(|| reference_e22d30ae3918bcf6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F21B2BA5B63D4D6E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f21b2ba5b63d4d6e(regime);
                    bencher.iter(|| native_f21b2ba5b63d4d6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F21B2BA5B63D4D6E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f21b2ba5b63d4d6e(regime);
                    bencher.iter(|| rust_f21b2ba5b63d4d6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F21B2BA5B63D4D6E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f21b2ba5b63d4d6e(regime);
                    bencher.iter(|| reference_f21b2ba5b63d4d6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F25237E05667D64F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f25237e05667d64f(regime);
                    bencher.iter(|| native_f25237e05667d64f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F25237E05667D64F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f25237e05667d64f(regime);
                    bencher.iter(|| rust_f25237e05667d64f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F25237E05667D64F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f25237e05667d64f(regime);
                    bencher.iter(|| reference_f25237e05667d64f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F5E89AB8BAF939BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f5e89ab8baf939bb(regime);
                    bencher.iter(|| native_f5e89ab8baf939bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F5E89AB8BAF939BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f5e89ab8baf939bb(regime);
                    bencher.iter(|| rust_f5e89ab8baf939bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F5E89AB8BAF939BB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f5e89ab8baf939bb(regime);
                    bencher.iter(|| reference_f5e89ab8baf939bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FE338C74C92F5130.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fe338c74c92f5130(regime);
                    bencher.iter(|| native_fe338c74c92f5130(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FE338C74C92F5130.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fe338c74c92f5130(regime);
                    bencher.iter(|| rust_fe338c74c92f5130(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FE338C74C92F5130.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fe338c74c92f5130(regime);
                    bencher.iter(|| reference_fe338c74c92f5130(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2A068287C5A3AF50.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2a068287c5a3af50(regime);
                    bencher.iter(|| native_2a068287c5a3af50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2A068287C5A3AF50.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2a068287c5a3af50(regime);
                    bencher.iter(|| rust_2a068287c5a3af50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2A068287C5A3AF50.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2a068287c5a3af50(regime);
                    bencher.iter(|| reference_2a068287c5a3af50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B10F4D7FC59277D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b10f4d7fc59277d5(regime);
                    bencher.iter(|| native_b10f4d7fc59277d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B10F4D7FC59277D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b10f4d7fc59277d5(regime);
                    bencher.iter(|| rust_b10f4d7fc59277d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B10F4D7FC59277D5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b10f4d7fc59277d5(regime);
                    bencher.iter(|| reference_b10f4d7fc59277d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_108221A68DCD360C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_108221a68dcd360c(regime);
                    bencher.iter(|| native_108221a68dcd360c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_108221A68DCD360C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_108221a68dcd360c(regime);
                    bencher.iter(|| rust_108221a68dcd360c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_108221A68DCD360C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_108221a68dcd360c(regime);
                    bencher.iter(|| reference_108221a68dcd360c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_25C1EB10268B1D29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_25c1eb10268b1d29(regime);
                    bencher.iter(|| native_25c1eb10268b1d29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_25C1EB10268B1D29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_25c1eb10268b1d29(regime);
                    bencher.iter(|| rust_25c1eb10268b1d29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_25C1EB10268B1D29.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_25c1eb10268b1d29(regime);
                    bencher.iter(|| reference_25c1eb10268b1d29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_72D650BDBF3444A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_72d650bdbf3444a9(regime);
                    bencher.iter(|| native_72d650bdbf3444a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_72D650BDBF3444A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_72d650bdbf3444a9(regime);
                    bencher.iter(|| rust_72d650bdbf3444a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_72D650BDBF3444A9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_72d650bdbf3444a9(regime);
                    bencher.iter(|| reference_72d650bdbf3444a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0397A845EFB6ACB6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0397a845efb6acb6(regime);
                    bencher.iter(|| native_0397a845efb6acb6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0397A845EFB6ACB6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0397a845efb6acb6(regime);
                    bencher.iter(|| rust_0397a845efb6acb6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0397A845EFB6ACB6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0397a845efb6acb6(regime);
                    bencher.iter(|| reference_0397a845efb6acb6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_14E830D72FBE35D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_14e830d72fbe35d1(regime);
                    bencher.iter(|| native_14e830d72fbe35d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_14E830D72FBE35D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_14e830d72fbe35d1(regime);
                    bencher.iter(|| rust_14e830d72fbe35d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_14E830D72FBE35D1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_14e830d72fbe35d1(regime);
                    bencher.iter(|| reference_14e830d72fbe35d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E7B34795726A7FC3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e7b34795726a7fc3(regime);
                    bencher.iter(|| native_e7b34795726a7fc3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E7B34795726A7FC3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e7b34795726a7fc3(regime);
                    bencher.iter(|| rust_e7b34795726a7fc3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E7B34795726A7FC3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e7b34795726a7fc3(regime);
                    bencher.iter(|| reference_e7b34795726a7fc3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_957EBF093A568A85.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_957ebf093a568a85(regime);
                    bencher.iter(|| native_957ebf093a568a85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_957EBF093A568A85.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_957ebf093a568a85(regime);
                    bencher.iter(|| rust_957ebf093a568a85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_957EBF093A568A85.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_957ebf093a568a85(regime);
                    bencher.iter(|| reference_957ebf093a568a85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E4537AE18DD15223.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e4537ae18dd15223(regime);
                    bencher.iter(|| native_e4537ae18dd15223(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E4537AE18DD15223.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e4537ae18dd15223(regime);
                    bencher.iter(|| rust_e4537ae18dd15223(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E4537AE18DD15223.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e4537ae18dd15223(regime);
                    bencher.iter(|| reference_e4537ae18dd15223(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_041AE6793FB07946.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_041ae6793fb07946(regime);
                    bencher.iter(|| native_041ae6793fb07946(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_041AE6793FB07946.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_041ae6793fb07946(regime);
                    bencher.iter(|| rust_041ae6793fb07946(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_041AE6793FB07946.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_041ae6793fb07946(regime);
                    bencher.iter(|| reference_041ae6793fb07946(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_065578EE80C7EC13.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_065578ee80c7ec13(regime);
                    bencher.iter(|| native_065578ee80c7ec13(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_065578EE80C7EC13.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_065578ee80c7ec13(regime);
                    bencher.iter(|| rust_065578ee80c7ec13(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_065578EE80C7EC13.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_065578ee80c7ec13(regime);
                    bencher.iter(|| reference_065578ee80c7ec13(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0CEBDAB7A6141030.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0cebdab7a6141030(regime);
                    bencher.iter(|| native_0cebdab7a6141030(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0CEBDAB7A6141030.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0cebdab7a6141030(regime);
                    bencher.iter(|| rust_0cebdab7a6141030(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0CEBDAB7A6141030.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0cebdab7a6141030(regime);
                    bencher.iter(|| reference_0cebdab7a6141030(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0E09C5BD7599580C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0e09c5bd7599580c(regime);
                    bencher.iter(|| native_0e09c5bd7599580c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0E09C5BD7599580C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0e09c5bd7599580c(regime);
                    bencher.iter(|| rust_0e09c5bd7599580c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0E09C5BD7599580C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0e09c5bd7599580c(regime);
                    bencher.iter(|| reference_0e09c5bd7599580c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_11B4CE40001B61B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_11b4ce40001b61b2(regime);
                    bencher.iter(|| native_11b4ce40001b61b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_11B4CE40001B61B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_11b4ce40001b61b2(regime);
                    bencher.iter(|| rust_11b4ce40001b61b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_11B4CE40001B61B2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_11b4ce40001b61b2(regime);
                    bencher.iter(|| reference_11b4ce40001b61b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_15D781BC7B827CDA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_15d781bc7b827cda(regime);
                    bencher.iter(|| native_15d781bc7b827cda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_15D781BC7B827CDA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_15d781bc7b827cda(regime);
                    bencher.iter(|| rust_15d781bc7b827cda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_15D781BC7B827CDA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_15d781bc7b827cda(regime);
                    bencher.iter(|| reference_15d781bc7b827cda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1AA82ACF4618A46A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1aa82acf4618a46a(regime);
                    bencher.iter(|| native_1aa82acf4618a46a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1AA82ACF4618A46A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1aa82acf4618a46a(regime);
                    bencher.iter(|| rust_1aa82acf4618a46a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1AA82ACF4618A46A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1aa82acf4618a46a(regime);
                    bencher.iter(|| reference_1aa82acf4618a46a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_209A20AD9D043058.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_209a20ad9d043058(regime);
                    bencher.iter(|| native_209a20ad9d043058(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_209A20AD9D043058.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_209a20ad9d043058(regime);
                    bencher.iter(|| rust_209a20ad9d043058(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_209A20AD9D043058.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_209a20ad9d043058(regime);
                    bencher.iter(|| reference_209a20ad9d043058(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2360737936E2DE20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2360737936e2de20(regime);
                    bencher.iter(|| native_2360737936e2de20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2360737936E2DE20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2360737936e2de20(regime);
                    bencher.iter(|| rust_2360737936e2de20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2360737936E2DE20.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2360737936e2de20(regime);
                    bencher.iter(|| reference_2360737936e2de20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_249B5EF1D5B4C7DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_249b5ef1d5b4c7db(regime);
                    bencher.iter(|| native_249b5ef1d5b4c7db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_249B5EF1D5B4C7DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_249b5ef1d5b4c7db(regime);
                    bencher.iter(|| rust_249b5ef1d5b4c7db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_249B5EF1D5B4C7DB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_249b5ef1d5b4c7db(regime);
                    bencher.iter(|| reference_249b5ef1d5b4c7db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2856778635F99480.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2856778635f99480(regime);
                    bencher.iter(|| native_2856778635f99480(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2856778635F99480.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2856778635f99480(regime);
                    bencher.iter(|| rust_2856778635f99480(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2856778635F99480.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2856778635f99480(regime);
                    bencher.iter(|| reference_2856778635f99480(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2F800A6ABB577CA8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2f800a6abb577ca8(regime);
                    bencher.iter(|| native_2f800a6abb577ca8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2F800A6ABB577CA8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2f800a6abb577ca8(regime);
                    bencher.iter(|| rust_2f800a6abb577ca8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F800A6ABB577CA8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f800a6abb577ca8(regime);
                    bencher.iter(|| reference_2f800a6abb577ca8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3079E90811027D46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3079e90811027d46(regime);
                    bencher.iter(|| native_3079e90811027d46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3079E90811027D46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3079e90811027d46(regime);
                    bencher.iter(|| rust_3079e90811027d46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3079E90811027D46.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3079e90811027d46(regime);
                    bencher.iter(|| reference_3079e90811027d46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_375E041C5838CD42.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_375e041c5838cd42(regime);
                    bencher.iter(|| native_375e041c5838cd42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_375E041C5838CD42.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_375e041c5838cd42(regime);
                    bencher.iter(|| rust_375e041c5838cd42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_375E041C5838CD42.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_375e041c5838cd42(regime);
                    bencher.iter(|| reference_375e041c5838cd42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_38FA5F9AF1A0A5ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_38fa5f9af1a0a5ed(regime);
                    bencher.iter(|| native_38fa5f9af1a0a5ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_38FA5F9AF1A0A5ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_38fa5f9af1a0a5ed(regime);
                    bencher.iter(|| rust_38fa5f9af1a0a5ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_38FA5F9AF1A0A5ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_38fa5f9af1a0a5ed(regime);
                    bencher.iter(|| reference_38fa5f9af1a0a5ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3A8B592D43B64318.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3a8b592d43b64318(regime);
                    bencher.iter(|| native_3a8b592d43b64318(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3A8B592D43B64318.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3a8b592d43b64318(regime);
                    bencher.iter(|| rust_3a8b592d43b64318(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3A8B592D43B64318.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3a8b592d43b64318(regime);
                    bencher.iter(|| reference_3a8b592d43b64318(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_DDDD9B146EBC36AB , RUST_DDDD9B146EBC36AB , REFERENCE_DDDD9B146EBC36AB , NATIVE_E22D30AE3918BCF6 , RUST_E22D30AE3918BCF6 , REFERENCE_E22D30AE3918BCF6 , NATIVE_F21B2BA5B63D4D6E , RUST_F21B2BA5B63D4D6E , REFERENCE_F21B2BA5B63D4D6E , NATIVE_F25237E05667D64F , RUST_F25237E05667D64F , REFERENCE_F25237E05667D64F , NATIVE_F5E89AB8BAF939BB , RUST_F5E89AB8BAF939BB , REFERENCE_F5E89AB8BAF939BB , NATIVE_FE338C74C92F5130 , RUST_FE338C74C92F5130 , REFERENCE_FE338C74C92F5130 , NATIVE_2A068287C5A3AF50 , RUST_2A068287C5A3AF50 , REFERENCE_2A068287C5A3AF50 , NATIVE_B10F4D7FC59277D5 , RUST_B10F4D7FC59277D5 , REFERENCE_B10F4D7FC59277D5 , NATIVE_108221A68DCD360C , RUST_108221A68DCD360C , REFERENCE_108221A68DCD360C , NATIVE_25C1EB10268B1D29 , RUST_25C1EB10268B1D29 , REFERENCE_25C1EB10268B1D29 , NATIVE_72D650BDBF3444A9 , RUST_72D650BDBF3444A9 , REFERENCE_72D650BDBF3444A9 , NATIVE_0397A845EFB6ACB6 , RUST_0397A845EFB6ACB6 , REFERENCE_0397A845EFB6ACB6 , NATIVE_14E830D72FBE35D1 , RUST_14E830D72FBE35D1 , REFERENCE_14E830D72FBE35D1 , NATIVE_E7B34795726A7FC3 , RUST_E7B34795726A7FC3 , REFERENCE_E7B34795726A7FC3 , NATIVE_957EBF093A568A85 , RUST_957EBF093A568A85 , REFERENCE_957EBF093A568A85 , NATIVE_E4537AE18DD15223 , RUST_E4537AE18DD15223 , REFERENCE_E4537AE18DD15223 , NATIVE_041AE6793FB07946 , RUST_041AE6793FB07946 , REFERENCE_041AE6793FB07946 , NATIVE_065578EE80C7EC13 , RUST_065578EE80C7EC13 , REFERENCE_065578EE80C7EC13 , NATIVE_0CEBDAB7A6141030 , RUST_0CEBDAB7A6141030 , REFERENCE_0CEBDAB7A6141030 , NATIVE_0E09C5BD7599580C , RUST_0E09C5BD7599580C , REFERENCE_0E09C5BD7599580C , NATIVE_11B4CE40001B61B2 , RUST_11B4CE40001B61B2 , REFERENCE_11B4CE40001B61B2 , NATIVE_15D781BC7B827CDA , RUST_15D781BC7B827CDA , REFERENCE_15D781BC7B827CDA , NATIVE_1AA82ACF4618A46A , RUST_1AA82ACF4618A46A , REFERENCE_1AA82ACF4618A46A , NATIVE_209A20AD9D043058 , RUST_209A20AD9D043058 , REFERENCE_209A20AD9D043058 , NATIVE_2360737936E2DE20 , RUST_2360737936E2DE20 , REFERENCE_2360737936E2DE20 , NATIVE_249B5EF1D5B4C7DB , RUST_249B5EF1D5B4C7DB , REFERENCE_249B5EF1D5B4C7DB , NATIVE_2856778635F99480 , RUST_2856778635F99480 , REFERENCE_2856778635F99480 , NATIVE_2F800A6ABB577CA8 , RUST_2F800A6ABB577CA8 , REFERENCE_2F800A6ABB577CA8 , NATIVE_3079E90811027D46 , RUST_3079E90811027D46 , REFERENCE_3079E90811027D46 , NATIVE_375E041C5838CD42 , RUST_375E041C5838CD42 , REFERENCE_375E041C5838CD42 , NATIVE_38FA5F9AF1A0A5ED , RUST_38FA5F9AF1A0A5ED , REFERENCE_38FA5F9AF1A0A5ED , NATIVE_3A8B592D43B64318 , RUST_3A8B592D43B64318 , REFERENCE_3A8B592D43B64318] , } , } ,);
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
