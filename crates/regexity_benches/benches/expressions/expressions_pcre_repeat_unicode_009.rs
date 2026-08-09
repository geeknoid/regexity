//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_009";
regexity::regex!(
    Native0,
    "(OC)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+) \\(Skype for Business\\)",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(OC)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+) \\(Skype for Business\\)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "(MusicDownloader)Lite/(\\d+)\\.(\\d+)\\.(\\d+) CFNetwork",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "(MusicDownloader)Lite/(\\d+)\\.(\\d+)\\.(\\d+) CFNetwork",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "(HbbTV)/(\\d+)\\.(\\d+)\\.(\\d+) \\(",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "(HbbTV)/(\\d+)\\.(\\d+)\\.(\\d+) \\(",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "(AVG)/(\\d+)\\.(\\d+)\\.(\\d+)\\.\\d+",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "(AVG)/(\\d+)\\.(\\d+)\\.(\\d+)\\.\\d+",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "(HuaweiBrowser)/(\\d+)\\.(\\d+)\\.(\\d+)\\.\\d+",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "(HuaweiBrowser)/(\\d+)\\.(\\d+)\\.(\\d+)\\.\\d+",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "(Antenna)/(\\d+) CFNetwork", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(Antenna)/(\\d+) CFNetwork", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "(Android) (\\d+);", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(Android) (\\d+);", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "(TopPodcasts)Pro/(\\d+) CFNetwork", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(TopPodcasts)Pro/(\\d+) CFNetwork", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "(sprd)\\-([^/]{1,50})/", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(sprd)\\-([^/]{1,50})/", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "(virtual)=\"([^\"]*?)\"", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "(virtual)=\"([^\"]*?)\"", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "(QGIS)\\/(\\d)\\.?0?(\\d{1,2})\\.?0?(\\d{1,2})",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "(QGIS)\\/(\\d)\\.?0?(\\d{1,2})\\.?0?(\\d{1,2})",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "(OLPC)/Update()\\.(\\d+)", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "(OLPC)/Update()\\.(\\d+)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "(CFNetwork)/(5)48\\.(0)\\.4.{0,100} Darwin/(1)1\\.0\\.0",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "(CFNetwork)/(5)48\\.(0)\\.4.{0,100} Darwin/(1)1\\.0\\.0",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "(CFNetwork)/(5)48\\.0\\.3.{0,100} Darwin/11\\.0\\.0",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "(CFNetwork)/(5)48\\.0\\.3.{0,100} Darwin/11\\.0\\.0",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "(HbbTV)/[0-9]+\\.[0-9]+\\.[0-9]+ \\( ?;(LG)E ?;([^;]{0,30})",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "(HbbTV)/[0-9]+\\.[0-9]+\\.[0-9]+ \\( ?;(LG)E ?;([^;]{0,30})",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "(Safari)/\\d+", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "(Safari)/\\d+", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "(WebTV)/\\d+.\\d+", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "(WebTV)/\\d+.\\d+", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "(Roadrunner)/IOS/\\d+/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "(Roadrunner)/IOS/\\d+/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "(Podkicker) \\S+/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "(Podkicker) \\S+/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "(Outlook-iOS)/\\d+\\.\\d+\\.prod\\.iphone \\((\\d+)\\.(\\d+)\\.(\\d+)\\)",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "(Outlook-iOS)/\\d+\\.\\d+\\.prod\\.iphone \\((\\d+)\\.(\\d+)\\.(\\d+)\\)",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "(BB10);.{1,200}Version/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "(BB10);.{1,200}Version/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "(Opera)/.{1,100}Opera Mobi.{1,100}Version/(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "(Opera)/.{1,100}Opera Mobi.{1,100}Version/(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "(Windows Phone) (?:OS[ /])?(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "(Windows Phone) (?:OS[ /])?(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "(SMART-TV); .{0,200} Tizen ", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "(SMART-TV); .{0,200} Tizen ", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "(TopBuzz) com.mobilesrepublic.newsrepublic/(\\d+).(\\d+).(\\d+)",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "(TopBuzz) com.mobilesrepublic.newsrepublic/(\\d+).(\\d+).(\\d+)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "(TopBuzz) com.topbuzz.videoen/(\\d+).(\\d+).(\\d+)",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "(TopBuzz) com.topbuzz.videoen/(\\d+).(\\d+).(\\d+)",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "(TopBuzz) com.alex.NewsMaster/(\\d+).(\\d+).(\\d+)",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "(TopBuzz) com.alex.NewsMaster/(\\d+).(\\d+).(\\d+)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "['\"]([a-z_][a-z0-9_]*)['\"]\\s*=>",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "['\"]([a-z_][a-z0-9_]*)['\"]\\s*=>", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "['\"](\\S+)['\"]\\s", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "['\"](\\S+)['\"]\\s", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "(?i)Trident/(.*?).0", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "(?i)Trident/(.*?).0", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "[a-zA-Z_]\\w*", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "[a-zA-Z_]\\w*", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "[&?]date=([^,]+),([^,&]+)", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "[&?]date=([^,]+),([^,&]+)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2057usize,
        id: "cd21a57f974e88ff",
        pattern: "(OC)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+) \\(Skype for Business\\)",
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
        index: 2032usize,
        id: "952455cab002660a",
        pattern: "(MusicDownloader)Lite/(\\d+)\\.(\\d+)\\.(\\d+) CFNetwork",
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
        index: 1968usize,
        id: "abde2ba6b054d53f",
        pattern: "(HbbTV)/(\\d+)\\.(\\d+)\\.(\\d+) \\(",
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
        index: 1812usize,
        id: "079c01727ca13712",
        pattern: "(AVG)/(\\d+)\\.(\\d+)\\.(\\d+)\\.\\d+",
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
        index: 1981usize,
        id: "3aa56607d5f15d6d",
        pattern: "(HuaweiBrowser)/(\\d+)\\.(\\d+)\\.(\\d+)\\.\\d+",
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
        index: 1828usize,
        id: "27776f1f1ee69313",
        pattern: "(Antenna)/(\\d+) CFNetwork",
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
        index: 1820usize,
        id: "4fa65627b5311d66",
        pattern: "(Android) (\\d+);",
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
        index: 2193usize,
        id: "98b5f1a67bad8647",
        pattern: "(TopPodcasts)Pro/(\\d+) CFNetwork",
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
        index: 3186usize,
        id: "78279b792b363043",
        pattern: "(sprd)\\-([^/]{1,50})/",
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
        index: 3234usize,
        id: "820edac49152b5ba",
        pattern: "(virtual)=\"([^\"]*?)\"",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/HttpKernel/HttpCache/Ssi.php",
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
        index: 2111usize,
        id: "9f28103bb4b17960",
        pattern: "(QGIS)\\/(\\d)\\.?0?(\\d{1,2})\\.?0?(\\d{1,2})",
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
        index: 2058usize,
        id: "c9aa471aa6e6b1eb",
        pattern: "(OLPC)/Update()\\.(\\d+)",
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
        index: 1870usize,
        id: "bcc6c4b4bd6f32a3",
        pattern: "(CFNetwork)/(5)48\\.(0)\\.4.{0,100} Darwin/(1)1\\.0\\.0",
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
        index: 1872usize,
        id: "79fd1eddd2f53bb0",
        pattern: "(CFNetwork)/(5)48\\.0\\.3.{0,100} Darwin/11\\.0\\.0",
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
        index: 1972usize,
        id: "b5baeade41d80e7c",
        pattern: "(HbbTV)/[0-9]+\\.[0-9]+\\.[0-9]+ \\( ?;(LG)E ?;([^;]{0,30})",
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
        index: 2150usize,
        id: "a66be0b6034f9b7c",
        pattern: "(Safari)/\\d+",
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
        index: 2241usize,
        id: "09a9ffd1d0620cf1",
        pattern: "(WebTV)/\\d+.\\d+",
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
        index: 2132usize,
        id: "1ee5226f63f2b149",
        pattern: "(Roadrunner)/IOS/\\d+/(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 2103usize,
        id: "68adbd5251fa8893",
        pattern: "(Podkicker) \\S+/(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 2080usize,
        id: "c9d53609039c33dd",
        pattern: "(Outlook-iOS)/\\d+\\.\\d+\\.prod\\.iphone \\((\\d+)\\.(\\d+)\\.(\\d+)\\)",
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
        index: 1843usize,
        id: "d18322bd10d8e4a4",
        pattern: "(BB10);.{1,200}Version/(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 2077usize,
        id: "1cea2f48e59deacd",
        pattern: "(Opera)/.{1,100}Opera Mobi.{1,100}Version/(\\d+)\\.(\\d+)",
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
        index: 2260usize,
        id: "5e57371f2330c425",
        pattern: "(Windows Phone) (?:OS[ /])?(\\d+)\\.(\\d+)",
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
        index: 2149usize,
        id: "5505f14309714047",
        pattern: "(SMART-TV); .{0,200} Tizen ",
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
        index: 2190usize,
        id: "18c17b8744e8f8cc",
        pattern: "(TopBuzz) com.mobilesrepublic.newsrepublic/(\\d+).(\\d+).(\\d+)",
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
        index: 2191usize,
        id: "1e1084eddebe18de",
        pattern: "(TopBuzz) com.topbuzz.videoen/(\\d+).(\\d+).(\\d+)",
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
        index: 2189usize,
        id: "4065f8d861efc681",
        pattern: "(TopBuzz) com.alex.NewsMaster/(\\d+).(\\d+).(\\d+)",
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
        index: 5372usize,
        id: "e25b2d7708281b60",
        pattern: "['\"]([a-z_][a-z0-9_]*)['\"]\\s*=>",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/Framework/Migration/MigrationIndexerSafeguard.php",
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
        index: 5373usize,
        id: "b347b8b51f6ac7b5",
        pattern: "['\"](\\S+)['\"]\\s",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/build/rebuild_xt",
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
        index: 1483usize,
        id: "aa46bb6c2bfea353",
        pattern: "(?i)Trident/(.*?).0",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/View/Users/statistics_data.ctp",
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
        index: 6190usize,
        id: "52e23ba1832ec6a3",
        pattern: "[a-zA-Z_]\\w*",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Security.php",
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
        index: 5364usize,
        id: "495a193bf9cee1bb",
        pattern: "[&?]date=([^,]+),([^,&]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/Archiver/Request.php",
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
    fn setup_native_cd21a57f974e88ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CD21A57F974E88FF,
        GROUP_NAME,
        "count_pcre_oc_d_d_d_cd21a57f974e88ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cd21a57f974e88ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cd21a57f974e88ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cd21a57f974e88ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cd21a57f974e88ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cd21a57f974e88ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cd21a57f974e88ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cd21a57f974e88ff)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cd21a57f974e88ff)]
    #[bench::space_run(args = (8usize), setup = setup_native_cd21a57f974e88ff)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cd21a57f974e88ff)]
    #[bench::alternating(args = (10usize), setup = setup_native_cd21a57f974e88ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cd21a57f974e88ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cd21a57f974e88ff)]
    fn native_cd21a57f974e88ff(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cd21a57f974e88ff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cd21a57f974e88ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CD21A57F974E88FF,
        GROUP_NAME,
        "count_rust_oc_d_d_d_cd21a57f974e88ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cd21a57f974e88ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cd21a57f974e88ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cd21a57f974e88ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cd21a57f974e88ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cd21a57f974e88ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cd21a57f974e88ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cd21a57f974e88ff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cd21a57f974e88ff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cd21a57f974e88ff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cd21a57f974e88ff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cd21a57f974e88ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cd21a57f974e88ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cd21a57f974e88ff)]
    fn rust_cd21a57f974e88ff(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cd21a57f974e88ff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cd21a57f974e88ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CD21A57F974E88FF,
        GROUP_NAME,
        "count_rust_oc_d_d_d_cd21a57f974e88ff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cd21a57f974e88ff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cd21a57f974e88ff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cd21a57f974e88ff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cd21a57f974e88ff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cd21a57f974e88ff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cd21a57f974e88ff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cd21a57f974e88ff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cd21a57f974e88ff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cd21a57f974e88ff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cd21a57f974e88ff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cd21a57f974e88ff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cd21a57f974e88ff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cd21a57f974e88ff)]
    fn reference_cd21a57f974e88ff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cd21a57f974e88ff"
        );
        std::hint::black_box(result)
    }
    fn setup_native_952455cab002660a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_952455CAB002660A,
        GROUP_NAME,
        "count_pcre_musicdownloader_lite_d_d_952455cab002660a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_952455cab002660a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_952455cab002660a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_952455cab002660a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_952455cab002660a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_952455cab002660a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_952455cab002660a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_952455cab002660a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_952455cab002660a)]
    #[bench::space_run(args = (8usize), setup = setup_native_952455cab002660a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_952455cab002660a)]
    #[bench::alternating(args = (10usize), setup = setup_native_952455cab002660a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_952455cab002660a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_952455cab002660a)]
    fn native_952455cab002660a(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_952455cab002660a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_952455cab002660a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_952455CAB002660A,
        GROUP_NAME,
        "count_rust_musicdownloader_lite_d_d_952455cab002660a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_952455cab002660a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_952455cab002660a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_952455cab002660a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_952455cab002660a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_952455cab002660a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_952455cab002660a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_952455cab002660a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_952455cab002660a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_952455cab002660a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_952455cab002660a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_952455cab002660a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_952455cab002660a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_952455cab002660a)]
    fn rust_952455cab002660a(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_952455cab002660a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_952455cab002660a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_952455CAB002660A,
        GROUP_NAME,
        "count_rust_musicdownloader_lite_d_d_952455cab002660a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_952455cab002660a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_952455cab002660a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_952455cab002660a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_952455cab002660a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_952455cab002660a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_952455cab002660a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_952455cab002660a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_952455cab002660a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_952455cab002660a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_952455cab002660a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_952455cab002660a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_952455cab002660a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_952455cab002660a)]
    fn reference_952455cab002660a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_952455cab002660a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_abde2ba6b054d53f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ABDE2BA6B054D53F,
        GROUP_NAME,
        "count_pcre_hbbtv_d_d_d_abde2ba6b054d53f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_abde2ba6b054d53f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_abde2ba6b054d53f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_abde2ba6b054d53f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_abde2ba6b054d53f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_abde2ba6b054d53f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_abde2ba6b054d53f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_abde2ba6b054d53f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_abde2ba6b054d53f)]
    #[bench::space_run(args = (8usize), setup = setup_native_abde2ba6b054d53f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_abde2ba6b054d53f)]
    #[bench::alternating(args = (10usize), setup = setup_native_abde2ba6b054d53f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_abde2ba6b054d53f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_abde2ba6b054d53f)]
    fn native_abde2ba6b054d53f(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_abde2ba6b054d53f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_abde2ba6b054d53f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ABDE2BA6B054D53F,
        GROUP_NAME,
        "count_rust_hbbtv_d_d_d_abde2ba6b054d53f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_abde2ba6b054d53f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_abde2ba6b054d53f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_abde2ba6b054d53f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_abde2ba6b054d53f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_abde2ba6b054d53f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_abde2ba6b054d53f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_abde2ba6b054d53f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_abde2ba6b054d53f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_abde2ba6b054d53f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_abde2ba6b054d53f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_abde2ba6b054d53f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_abde2ba6b054d53f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_abde2ba6b054d53f)]
    fn rust_abde2ba6b054d53f(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_abde2ba6b054d53f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_abde2ba6b054d53f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ABDE2BA6B054D53F,
        GROUP_NAME,
        "count_rust_hbbtv_d_d_d_abde2ba6b054d53f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_abde2ba6b054d53f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_abde2ba6b054d53f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_abde2ba6b054d53f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_abde2ba6b054d53f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_abde2ba6b054d53f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_abde2ba6b054d53f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_abde2ba6b054d53f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_abde2ba6b054d53f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_abde2ba6b054d53f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_abde2ba6b054d53f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_abde2ba6b054d53f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_abde2ba6b054d53f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_abde2ba6b054d53f)]
    fn reference_abde2ba6b054d53f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_abde2ba6b054d53f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_079c01727ca13712(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_079C01727CA13712,
        GROUP_NAME,
        "count_pcre_avg_d_d_d_079c01727ca13712"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_079c01727ca13712)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_079c01727ca13712)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_079c01727ca13712)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_079c01727ca13712)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_079c01727ca13712)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_079c01727ca13712)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_079c01727ca13712)]
    #[bench::zero_run(args = (7usize), setup = setup_native_079c01727ca13712)]
    #[bench::space_run(args = (8usize), setup = setup_native_079c01727ca13712)]
    #[bench::newline_run(args = (9usize), setup = setup_native_079c01727ca13712)]
    #[bench::alternating(args = (10usize), setup = setup_native_079c01727ca13712)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_079c01727ca13712)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_079c01727ca13712)]
    fn native_079c01727ca13712(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_079c01727ca13712"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_079c01727ca13712(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_079C01727CA13712,
        GROUP_NAME,
        "count_rust_avg_d_d_d_079c01727ca13712"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_079c01727ca13712)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_079c01727ca13712)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_079c01727ca13712)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_079c01727ca13712)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_079c01727ca13712)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_079c01727ca13712)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_079c01727ca13712)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_079c01727ca13712)]
    #[bench::space_run(args = (8usize), setup = setup_rust_079c01727ca13712)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_079c01727ca13712)]
    #[bench::alternating(args = (10usize), setup = setup_rust_079c01727ca13712)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_079c01727ca13712)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_079c01727ca13712)]
    fn rust_079c01727ca13712(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_079c01727ca13712"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_079c01727ca13712(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_079C01727CA13712,
        GROUP_NAME,
        "count_rust_avg_d_d_d_079c01727ca13712"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_079c01727ca13712)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_079c01727ca13712)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_079c01727ca13712)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_079c01727ca13712)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_079c01727ca13712)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_079c01727ca13712)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_079c01727ca13712)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_079c01727ca13712)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_079c01727ca13712)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_079c01727ca13712)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_079c01727ca13712)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_079c01727ca13712)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_079c01727ca13712)]
    fn reference_079c01727ca13712(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_079c01727ca13712"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3aa56607d5f15d6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3AA56607D5F15D6D,
        GROUP_NAME,
        "count_pcre_huaweibrowser_d_d_d_3aa56607d5f15d6d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3aa56607d5f15d6d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3aa56607d5f15d6d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3aa56607d5f15d6d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3aa56607d5f15d6d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3aa56607d5f15d6d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3aa56607d5f15d6d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3aa56607d5f15d6d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3aa56607d5f15d6d)]
    #[bench::space_run(args = (8usize), setup = setup_native_3aa56607d5f15d6d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3aa56607d5f15d6d)]
    #[bench::alternating(args = (10usize), setup = setup_native_3aa56607d5f15d6d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3aa56607d5f15d6d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3aa56607d5f15d6d)]
    fn native_3aa56607d5f15d6d(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3aa56607d5f15d6d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3aa56607d5f15d6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3AA56607D5F15D6D,
        GROUP_NAME,
        "count_rust_huaweibrowser_d_d_d_3aa56607d5f15d6d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3aa56607d5f15d6d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3aa56607d5f15d6d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3aa56607d5f15d6d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3aa56607d5f15d6d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3aa56607d5f15d6d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3aa56607d5f15d6d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3aa56607d5f15d6d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3aa56607d5f15d6d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3aa56607d5f15d6d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3aa56607d5f15d6d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3aa56607d5f15d6d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3aa56607d5f15d6d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3aa56607d5f15d6d)]
    fn rust_3aa56607d5f15d6d(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3aa56607d5f15d6d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3aa56607d5f15d6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3AA56607D5F15D6D,
        GROUP_NAME,
        "count_rust_huaweibrowser_d_d_d_3aa56607d5f15d6d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3aa56607d5f15d6d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3aa56607d5f15d6d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3aa56607d5f15d6d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3aa56607d5f15d6d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3aa56607d5f15d6d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3aa56607d5f15d6d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3aa56607d5f15d6d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3aa56607d5f15d6d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3aa56607d5f15d6d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3aa56607d5f15d6d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3aa56607d5f15d6d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3aa56607d5f15d6d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3aa56607d5f15d6d)]
    fn reference_3aa56607d5f15d6d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3aa56607d5f15d6d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_27776f1f1ee69313(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_27776F1F1EE69313,
        GROUP_NAME,
        "count_pcre_antenna_d_cfnetwork_27776f1f1ee69313"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_27776f1f1ee69313)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_27776f1f1ee69313)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_27776f1f1ee69313)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_27776f1f1ee69313)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_27776f1f1ee69313)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_27776f1f1ee69313)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_27776f1f1ee69313)]
    #[bench::zero_run(args = (7usize), setup = setup_native_27776f1f1ee69313)]
    #[bench::space_run(args = (8usize), setup = setup_native_27776f1f1ee69313)]
    #[bench::newline_run(args = (9usize), setup = setup_native_27776f1f1ee69313)]
    #[bench::alternating(args = (10usize), setup = setup_native_27776f1f1ee69313)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_27776f1f1ee69313)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_27776f1f1ee69313)]
    fn native_27776f1f1ee69313(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_27776f1f1ee69313"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_27776f1f1ee69313(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_27776F1F1EE69313,
        GROUP_NAME,
        "count_rust_antenna_d_cfnetwork_27776f1f1ee69313"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_27776f1f1ee69313)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_27776f1f1ee69313)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_27776f1f1ee69313)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_27776f1f1ee69313)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_27776f1f1ee69313)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_27776f1f1ee69313)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_27776f1f1ee69313)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_27776f1f1ee69313)]
    #[bench::space_run(args = (8usize), setup = setup_rust_27776f1f1ee69313)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_27776f1f1ee69313)]
    #[bench::alternating(args = (10usize), setup = setup_rust_27776f1f1ee69313)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_27776f1f1ee69313)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_27776f1f1ee69313)]
    fn rust_27776f1f1ee69313(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_27776f1f1ee69313"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_27776f1f1ee69313(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_27776F1F1EE69313,
        GROUP_NAME,
        "count_rust_antenna_d_cfnetwork_27776f1f1ee69313"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_27776f1f1ee69313)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_27776f1f1ee69313)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_27776f1f1ee69313)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_27776f1f1ee69313)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_27776f1f1ee69313)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_27776f1f1ee69313)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_27776f1f1ee69313)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_27776f1f1ee69313)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_27776f1f1ee69313)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_27776f1f1ee69313)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_27776f1f1ee69313)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_27776f1f1ee69313)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_27776f1f1ee69313)]
    fn reference_27776f1f1ee69313(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_27776f1f1ee69313"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4fa65627b5311d66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4FA65627B5311D66,
        GROUP_NAME,
        "count_pcre_android_d_4fa65627b5311d66"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4fa65627b5311d66)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4fa65627b5311d66)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4fa65627b5311d66)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4fa65627b5311d66)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4fa65627b5311d66)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4fa65627b5311d66)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4fa65627b5311d66)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4fa65627b5311d66)]
    #[bench::space_run(args = (8usize), setup = setup_native_4fa65627b5311d66)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4fa65627b5311d66)]
    #[bench::alternating(args = (10usize), setup = setup_native_4fa65627b5311d66)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4fa65627b5311d66)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4fa65627b5311d66)]
    fn native_4fa65627b5311d66(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4fa65627b5311d66"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4fa65627b5311d66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4FA65627B5311D66,
        GROUP_NAME,
        "count_rust_android_d_4fa65627b5311d66"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4fa65627b5311d66)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4fa65627b5311d66)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4fa65627b5311d66)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4fa65627b5311d66)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4fa65627b5311d66)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4fa65627b5311d66)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4fa65627b5311d66)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4fa65627b5311d66)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4fa65627b5311d66)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4fa65627b5311d66)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4fa65627b5311d66)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4fa65627b5311d66)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4fa65627b5311d66)]
    fn rust_4fa65627b5311d66(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4fa65627b5311d66"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4fa65627b5311d66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4FA65627B5311D66,
        GROUP_NAME,
        "count_rust_android_d_4fa65627b5311d66"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4fa65627b5311d66)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4fa65627b5311d66)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4fa65627b5311d66)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4fa65627b5311d66)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4fa65627b5311d66)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4fa65627b5311d66)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4fa65627b5311d66)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4fa65627b5311d66)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4fa65627b5311d66)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4fa65627b5311d66)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4fa65627b5311d66)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4fa65627b5311d66)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4fa65627b5311d66)]
    fn reference_4fa65627b5311d66(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4fa65627b5311d66"
        );
        std::hint::black_box(result)
    }
    fn setup_native_98b5f1a67bad8647(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_98B5F1A67BAD8647,
        GROUP_NAME,
        "count_pcre_toppodcasts_pro_d_cfnetwork_98b5f1a67bad8647"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_98b5f1a67bad8647)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_98b5f1a67bad8647)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_98b5f1a67bad8647)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_98b5f1a67bad8647)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_98b5f1a67bad8647)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_98b5f1a67bad8647)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_98b5f1a67bad8647)]
    #[bench::zero_run(args = (7usize), setup = setup_native_98b5f1a67bad8647)]
    #[bench::space_run(args = (8usize), setup = setup_native_98b5f1a67bad8647)]
    #[bench::newline_run(args = (9usize), setup = setup_native_98b5f1a67bad8647)]
    #[bench::alternating(args = (10usize), setup = setup_native_98b5f1a67bad8647)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_98b5f1a67bad8647)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_98b5f1a67bad8647)]
    fn native_98b5f1a67bad8647(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_98b5f1a67bad8647"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_98b5f1a67bad8647(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_98B5F1A67BAD8647,
        GROUP_NAME,
        "count_rust_toppodcasts_pro_d_cfnetwork_98b5f1a67bad8647"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_98b5f1a67bad8647)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_98b5f1a67bad8647)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_98b5f1a67bad8647)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_98b5f1a67bad8647)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_98b5f1a67bad8647)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_98b5f1a67bad8647)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_98b5f1a67bad8647)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_98b5f1a67bad8647)]
    #[bench::space_run(args = (8usize), setup = setup_rust_98b5f1a67bad8647)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_98b5f1a67bad8647)]
    #[bench::alternating(args = (10usize), setup = setup_rust_98b5f1a67bad8647)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_98b5f1a67bad8647)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_98b5f1a67bad8647)]
    fn rust_98b5f1a67bad8647(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_98b5f1a67bad8647"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_98b5f1a67bad8647(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_98B5F1A67BAD8647,
        GROUP_NAME,
        "count_rust_toppodcasts_pro_d_cfnetwork_98b5f1a67bad8647"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_98b5f1a67bad8647)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_98b5f1a67bad8647)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_98b5f1a67bad8647)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_98b5f1a67bad8647)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_98b5f1a67bad8647)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_98b5f1a67bad8647)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_98b5f1a67bad8647)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_98b5f1a67bad8647)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_98b5f1a67bad8647)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_98b5f1a67bad8647)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_98b5f1a67bad8647)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_98b5f1a67bad8647)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_98b5f1a67bad8647)]
    fn reference_98b5f1a67bad8647(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_98b5f1a67bad8647"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_78279b792b363043(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_78279B792B363043,
        GROUP_NAME,
        "count_rust_sprd_1_50_78279b792b363043"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_78279b792b363043)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_78279b792b363043)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_78279b792b363043)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_78279b792b363043)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_78279b792b363043)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_78279b792b363043)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_78279b792b363043)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_78279b792b363043)]
    #[bench::space_run(args = (8usize), setup = setup_rust_78279b792b363043)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_78279b792b363043)]
    #[bench::alternating(args = (10usize), setup = setup_rust_78279b792b363043)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_78279b792b363043)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_78279b792b363043)]
    fn rust_78279b792b363043(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_78279b792b363043"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_78279b792b363043(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_78279B792B363043,
        GROUP_NAME,
        "count_rust_sprd_1_50_78279b792b363043"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_78279b792b363043)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_78279b792b363043)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_78279b792b363043)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_78279b792b363043)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_78279b792b363043)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_78279b792b363043)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_78279b792b363043)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_78279b792b363043)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_78279b792b363043)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_78279b792b363043)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_78279b792b363043)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_78279b792b363043)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_78279b792b363043)]
    fn reference_78279b792b363043(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_78279b792b363043"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_820edac49152b5ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_820EDAC49152B5BA,
        GROUP_NAME,
        "count_rust_virtual_820edac49152b5ba"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_820edac49152b5ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_820edac49152b5ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_820edac49152b5ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_820edac49152b5ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_820edac49152b5ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_820edac49152b5ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_820edac49152b5ba)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_820edac49152b5ba)]
    #[bench::space_run(args = (8usize), setup = setup_rust_820edac49152b5ba)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_820edac49152b5ba)]
    #[bench::alternating(args = (10usize), setup = setup_rust_820edac49152b5ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_820edac49152b5ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_820edac49152b5ba)]
    fn rust_820edac49152b5ba(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_820edac49152b5ba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_820edac49152b5ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_820EDAC49152B5BA,
        GROUP_NAME,
        "count_rust_virtual_820edac49152b5ba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_820edac49152b5ba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_820edac49152b5ba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_820edac49152b5ba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_820edac49152b5ba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_820edac49152b5ba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_820edac49152b5ba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_820edac49152b5ba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_820edac49152b5ba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_820edac49152b5ba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_820edac49152b5ba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_820edac49152b5ba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_820edac49152b5ba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_820edac49152b5ba)]
    fn reference_820edac49152b5ba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_820edac49152b5ba"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9f28103bb4b17960(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9F28103BB4B17960,
        GROUP_NAME,
        "count_pcre_qgis_d_0_d_9f28103bb4b17960"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9f28103bb4b17960)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9f28103bb4b17960)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9f28103bb4b17960)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9f28103bb4b17960)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9f28103bb4b17960)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9f28103bb4b17960)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9f28103bb4b17960)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9f28103bb4b17960)]
    #[bench::space_run(args = (8usize), setup = setup_native_9f28103bb4b17960)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9f28103bb4b17960)]
    #[bench::alternating(args = (10usize), setup = setup_native_9f28103bb4b17960)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9f28103bb4b17960)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9f28103bb4b17960)]
    fn native_9f28103bb4b17960(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9f28103bb4b17960"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9f28103bb4b17960(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9F28103BB4B17960,
        GROUP_NAME,
        "count_rust_qgis_d_0_d_9f28103bb4b17960"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9f28103bb4b17960)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9f28103bb4b17960)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9f28103bb4b17960)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9f28103bb4b17960)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9f28103bb4b17960)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9f28103bb4b17960)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9f28103bb4b17960)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9f28103bb4b17960)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9f28103bb4b17960)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9f28103bb4b17960)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9f28103bb4b17960)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9f28103bb4b17960)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9f28103bb4b17960)]
    fn rust_9f28103bb4b17960(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9f28103bb4b17960"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9f28103bb4b17960(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9F28103BB4B17960,
        GROUP_NAME,
        "count_rust_qgis_d_0_d_9f28103bb4b17960"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9f28103bb4b17960)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9f28103bb4b17960)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9f28103bb4b17960)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9f28103bb4b17960)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9f28103bb4b17960)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9f28103bb4b17960)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9f28103bb4b17960)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9f28103bb4b17960)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9f28103bb4b17960)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9f28103bb4b17960)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9f28103bb4b17960)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9f28103bb4b17960)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9f28103bb4b17960)]
    fn reference_9f28103bb4b17960(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9f28103bb4b17960"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c9aa471aa6e6b1eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C9AA471AA6E6B1EB,
        GROUP_NAME,
        "count_pcre_olpc_update_d_c9aa471aa6e6b1eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c9aa471aa6e6b1eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c9aa471aa6e6b1eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c9aa471aa6e6b1eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c9aa471aa6e6b1eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c9aa471aa6e6b1eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c9aa471aa6e6b1eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c9aa471aa6e6b1eb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c9aa471aa6e6b1eb)]
    #[bench::space_run(args = (8usize), setup = setup_native_c9aa471aa6e6b1eb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c9aa471aa6e6b1eb)]
    #[bench::alternating(args = (10usize), setup = setup_native_c9aa471aa6e6b1eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c9aa471aa6e6b1eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c9aa471aa6e6b1eb)]
    fn native_c9aa471aa6e6b1eb(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c9aa471aa6e6b1eb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c9aa471aa6e6b1eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C9AA471AA6E6B1EB,
        GROUP_NAME,
        "count_rust_olpc_update_d_c9aa471aa6e6b1eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c9aa471aa6e6b1eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c9aa471aa6e6b1eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c9aa471aa6e6b1eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c9aa471aa6e6b1eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c9aa471aa6e6b1eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c9aa471aa6e6b1eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c9aa471aa6e6b1eb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c9aa471aa6e6b1eb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c9aa471aa6e6b1eb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c9aa471aa6e6b1eb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c9aa471aa6e6b1eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c9aa471aa6e6b1eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c9aa471aa6e6b1eb)]
    fn rust_c9aa471aa6e6b1eb(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c9aa471aa6e6b1eb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c9aa471aa6e6b1eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C9AA471AA6E6B1EB,
        GROUP_NAME,
        "count_rust_olpc_update_d_c9aa471aa6e6b1eb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c9aa471aa6e6b1eb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c9aa471aa6e6b1eb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c9aa471aa6e6b1eb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c9aa471aa6e6b1eb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c9aa471aa6e6b1eb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c9aa471aa6e6b1eb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c9aa471aa6e6b1eb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c9aa471aa6e6b1eb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c9aa471aa6e6b1eb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c9aa471aa6e6b1eb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c9aa471aa6e6b1eb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c9aa471aa6e6b1eb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c9aa471aa6e6b1eb)]
    fn reference_c9aa471aa6e6b1eb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c9aa471aa6e6b1eb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bcc6c4b4bd6f32a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BCC6C4B4BD6F32A3,
        GROUP_NAME,
        "count_rust_cfnetwork_5_48_0_bcc6c4b4bd6f32a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bcc6c4b4bd6f32a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bcc6c4b4bd6f32a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bcc6c4b4bd6f32a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bcc6c4b4bd6f32a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bcc6c4b4bd6f32a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bcc6c4b4bd6f32a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bcc6c4b4bd6f32a3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bcc6c4b4bd6f32a3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bcc6c4b4bd6f32a3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bcc6c4b4bd6f32a3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bcc6c4b4bd6f32a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bcc6c4b4bd6f32a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bcc6c4b4bd6f32a3)]
    fn rust_bcc6c4b4bd6f32a3(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bcc6c4b4bd6f32a3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bcc6c4b4bd6f32a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BCC6C4B4BD6F32A3,
        GROUP_NAME,
        "count_rust_cfnetwork_5_48_0_bcc6c4b4bd6f32a3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bcc6c4b4bd6f32a3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bcc6c4b4bd6f32a3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bcc6c4b4bd6f32a3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bcc6c4b4bd6f32a3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bcc6c4b4bd6f32a3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bcc6c4b4bd6f32a3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bcc6c4b4bd6f32a3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bcc6c4b4bd6f32a3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bcc6c4b4bd6f32a3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bcc6c4b4bd6f32a3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bcc6c4b4bd6f32a3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bcc6c4b4bd6f32a3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bcc6c4b4bd6f32a3)]
    fn reference_bcc6c4b4bd6f32a3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bcc6c4b4bd6f32a3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_79fd1eddd2f53bb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_79FD1EDDD2F53BB0,
        GROUP_NAME,
        "count_rust_cfnetwork_5_48_0_79fd1eddd2f53bb0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_79fd1eddd2f53bb0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_79fd1eddd2f53bb0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_79fd1eddd2f53bb0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_79fd1eddd2f53bb0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_79fd1eddd2f53bb0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_79fd1eddd2f53bb0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_79fd1eddd2f53bb0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_79fd1eddd2f53bb0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_79fd1eddd2f53bb0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_79fd1eddd2f53bb0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_79fd1eddd2f53bb0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_79fd1eddd2f53bb0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_79fd1eddd2f53bb0)]
    fn rust_79fd1eddd2f53bb0(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_79fd1eddd2f53bb0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_79fd1eddd2f53bb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_79FD1EDDD2F53BB0,
        GROUP_NAME,
        "count_rust_cfnetwork_5_48_0_79fd1eddd2f53bb0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_79fd1eddd2f53bb0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_79fd1eddd2f53bb0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_79fd1eddd2f53bb0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_79fd1eddd2f53bb0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_79fd1eddd2f53bb0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_79fd1eddd2f53bb0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_79fd1eddd2f53bb0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_79fd1eddd2f53bb0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_79fd1eddd2f53bb0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_79fd1eddd2f53bb0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_79fd1eddd2f53bb0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_79fd1eddd2f53bb0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_79fd1eddd2f53bb0)]
    fn reference_79fd1eddd2f53bb0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_79fd1eddd2f53bb0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b5baeade41d80e7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B5BAEADE41D80E7C,
        GROUP_NAME,
        "count_pcre_hbbtv_0_9_0_b5baeade41d80e7c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b5baeade41d80e7c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b5baeade41d80e7c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b5baeade41d80e7c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b5baeade41d80e7c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b5baeade41d80e7c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b5baeade41d80e7c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b5baeade41d80e7c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b5baeade41d80e7c)]
    #[bench::space_run(args = (8usize), setup = setup_native_b5baeade41d80e7c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b5baeade41d80e7c)]
    #[bench::alternating(args = (10usize), setup = setup_native_b5baeade41d80e7c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b5baeade41d80e7c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b5baeade41d80e7c)]
    fn native_b5baeade41d80e7c(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b5baeade41d80e7c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b5baeade41d80e7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B5BAEADE41D80E7C,
        GROUP_NAME,
        "count_rust_hbbtv_0_9_0_b5baeade41d80e7c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b5baeade41d80e7c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b5baeade41d80e7c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b5baeade41d80e7c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b5baeade41d80e7c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b5baeade41d80e7c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b5baeade41d80e7c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b5baeade41d80e7c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b5baeade41d80e7c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b5baeade41d80e7c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b5baeade41d80e7c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b5baeade41d80e7c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b5baeade41d80e7c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b5baeade41d80e7c)]
    fn rust_b5baeade41d80e7c(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b5baeade41d80e7c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b5baeade41d80e7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B5BAEADE41D80E7C,
        GROUP_NAME,
        "count_rust_hbbtv_0_9_0_b5baeade41d80e7c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b5baeade41d80e7c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b5baeade41d80e7c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b5baeade41d80e7c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b5baeade41d80e7c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b5baeade41d80e7c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b5baeade41d80e7c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b5baeade41d80e7c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b5baeade41d80e7c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b5baeade41d80e7c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b5baeade41d80e7c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b5baeade41d80e7c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b5baeade41d80e7c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b5baeade41d80e7c)]
    fn reference_b5baeade41d80e7c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b5baeade41d80e7c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a66be0b6034f9b7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A66BE0B6034F9B7C,
        GROUP_NAME,
        "count_rust_safari_d_a66be0b6034f9b7c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a66be0b6034f9b7c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a66be0b6034f9b7c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a66be0b6034f9b7c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a66be0b6034f9b7c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a66be0b6034f9b7c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a66be0b6034f9b7c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a66be0b6034f9b7c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a66be0b6034f9b7c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a66be0b6034f9b7c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a66be0b6034f9b7c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a66be0b6034f9b7c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a66be0b6034f9b7c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a66be0b6034f9b7c)]
    fn rust_a66be0b6034f9b7c(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a66be0b6034f9b7c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a66be0b6034f9b7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A66BE0B6034F9B7C,
        GROUP_NAME,
        "count_rust_safari_d_a66be0b6034f9b7c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a66be0b6034f9b7c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a66be0b6034f9b7c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a66be0b6034f9b7c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a66be0b6034f9b7c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a66be0b6034f9b7c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a66be0b6034f9b7c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a66be0b6034f9b7c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a66be0b6034f9b7c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a66be0b6034f9b7c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a66be0b6034f9b7c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a66be0b6034f9b7c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a66be0b6034f9b7c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a66be0b6034f9b7c)]
    fn reference_a66be0b6034f9b7c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a66be0b6034f9b7c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09a9ffd1d0620cf1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_09A9FFD1D0620CF1,
        GROUP_NAME,
        "count_rust_webtv_d_d_09a9ffd1d0620cf1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_09a9ffd1d0620cf1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09a9ffd1d0620cf1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09a9ffd1d0620cf1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09a9ffd1d0620cf1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09a9ffd1d0620cf1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09a9ffd1d0620cf1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09a9ffd1d0620cf1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09a9ffd1d0620cf1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09a9ffd1d0620cf1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09a9ffd1d0620cf1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09a9ffd1d0620cf1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09a9ffd1d0620cf1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09a9ffd1d0620cf1)]
    fn rust_09a9ffd1d0620cf1(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09a9ffd1d0620cf1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09a9ffd1d0620cf1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09A9FFD1D0620CF1,
        GROUP_NAME,
        "count_rust_webtv_d_d_09a9ffd1d0620cf1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09a9ffd1d0620cf1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09a9ffd1d0620cf1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09a9ffd1d0620cf1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09a9ffd1d0620cf1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09a9ffd1d0620cf1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09a9ffd1d0620cf1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09a9ffd1d0620cf1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09a9ffd1d0620cf1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09a9ffd1d0620cf1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09a9ffd1d0620cf1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09a9ffd1d0620cf1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09a9ffd1d0620cf1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09a9ffd1d0620cf1)]
    fn reference_09a9ffd1d0620cf1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09a9ffd1d0620cf1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1ee5226f63f2b149(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1EE5226F63F2B149,
        GROUP_NAME,
        "count_pcre_roadrunner_ios_d_d_1ee5226f63f2b149"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1ee5226f63f2b149)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1ee5226f63f2b149)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1ee5226f63f2b149)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1ee5226f63f2b149)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1ee5226f63f2b149)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1ee5226f63f2b149)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1ee5226f63f2b149)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1ee5226f63f2b149)]
    #[bench::space_run(args = (8usize), setup = setup_native_1ee5226f63f2b149)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1ee5226f63f2b149)]
    #[bench::alternating(args = (10usize), setup = setup_native_1ee5226f63f2b149)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1ee5226f63f2b149)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1ee5226f63f2b149)]
    fn native_1ee5226f63f2b149(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1ee5226f63f2b149"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1ee5226f63f2b149(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1EE5226F63F2B149,
        GROUP_NAME,
        "count_rust_roadrunner_ios_d_d_1ee5226f63f2b149"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1ee5226f63f2b149)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1ee5226f63f2b149)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1ee5226f63f2b149)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1ee5226f63f2b149)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1ee5226f63f2b149)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1ee5226f63f2b149)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1ee5226f63f2b149)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1ee5226f63f2b149)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1ee5226f63f2b149)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1ee5226f63f2b149)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1ee5226f63f2b149)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1ee5226f63f2b149)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1ee5226f63f2b149)]
    fn rust_1ee5226f63f2b149(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1ee5226f63f2b149"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1ee5226f63f2b149(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1EE5226F63F2B149,
        GROUP_NAME,
        "count_rust_roadrunner_ios_d_d_1ee5226f63f2b149"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1ee5226f63f2b149)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1ee5226f63f2b149)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1ee5226f63f2b149)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1ee5226f63f2b149)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1ee5226f63f2b149)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1ee5226f63f2b149)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1ee5226f63f2b149)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1ee5226f63f2b149)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1ee5226f63f2b149)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1ee5226f63f2b149)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1ee5226f63f2b149)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1ee5226f63f2b149)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1ee5226f63f2b149)]
    fn reference_1ee5226f63f2b149(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1ee5226f63f2b149"
        );
        std::hint::black_box(result)
    }
    fn setup_native_68adbd5251fa8893(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_68ADBD5251FA8893,
        GROUP_NAME,
        "count_pcre_podkicker_s_d_d_68adbd5251fa8893"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_68adbd5251fa8893)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_68adbd5251fa8893)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_68adbd5251fa8893)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_68adbd5251fa8893)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_68adbd5251fa8893)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_68adbd5251fa8893)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_68adbd5251fa8893)]
    #[bench::zero_run(args = (7usize), setup = setup_native_68adbd5251fa8893)]
    #[bench::space_run(args = (8usize), setup = setup_native_68adbd5251fa8893)]
    #[bench::newline_run(args = (9usize), setup = setup_native_68adbd5251fa8893)]
    #[bench::alternating(args = (10usize), setup = setup_native_68adbd5251fa8893)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_68adbd5251fa8893)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_68adbd5251fa8893)]
    fn native_68adbd5251fa8893(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_68adbd5251fa8893"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_68adbd5251fa8893(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_68ADBD5251FA8893,
        GROUP_NAME,
        "count_rust_podkicker_s_d_d_68adbd5251fa8893"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_68adbd5251fa8893)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_68adbd5251fa8893)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_68adbd5251fa8893)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_68adbd5251fa8893)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_68adbd5251fa8893)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_68adbd5251fa8893)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_68adbd5251fa8893)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_68adbd5251fa8893)]
    #[bench::space_run(args = (8usize), setup = setup_rust_68adbd5251fa8893)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_68adbd5251fa8893)]
    #[bench::alternating(args = (10usize), setup = setup_rust_68adbd5251fa8893)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_68adbd5251fa8893)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_68adbd5251fa8893)]
    fn rust_68adbd5251fa8893(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_68adbd5251fa8893"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_68adbd5251fa8893(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_68ADBD5251FA8893,
        GROUP_NAME,
        "count_rust_podkicker_s_d_d_68adbd5251fa8893"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_68adbd5251fa8893)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_68adbd5251fa8893)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_68adbd5251fa8893)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_68adbd5251fa8893)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_68adbd5251fa8893)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_68adbd5251fa8893)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_68adbd5251fa8893)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_68adbd5251fa8893)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_68adbd5251fa8893)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_68adbd5251fa8893)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_68adbd5251fa8893)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_68adbd5251fa8893)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_68adbd5251fa8893)]
    fn reference_68adbd5251fa8893(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_68adbd5251fa8893"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c9d53609039c33dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C9D53609039C33DD,
        GROUP_NAME,
        "count_pcre_outlook_ios_d_d_c9d53609039c33dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c9d53609039c33dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c9d53609039c33dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c9d53609039c33dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c9d53609039c33dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c9d53609039c33dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c9d53609039c33dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c9d53609039c33dd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c9d53609039c33dd)]
    #[bench::space_run(args = (8usize), setup = setup_native_c9d53609039c33dd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c9d53609039c33dd)]
    #[bench::alternating(args = (10usize), setup = setup_native_c9d53609039c33dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c9d53609039c33dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c9d53609039c33dd)]
    fn native_c9d53609039c33dd(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c9d53609039c33dd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c9d53609039c33dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C9D53609039C33DD,
        GROUP_NAME,
        "count_rust_outlook_ios_d_d_c9d53609039c33dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c9d53609039c33dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c9d53609039c33dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c9d53609039c33dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c9d53609039c33dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c9d53609039c33dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c9d53609039c33dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c9d53609039c33dd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c9d53609039c33dd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c9d53609039c33dd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c9d53609039c33dd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c9d53609039c33dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c9d53609039c33dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c9d53609039c33dd)]
    fn rust_c9d53609039c33dd(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c9d53609039c33dd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c9d53609039c33dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C9D53609039C33DD,
        GROUP_NAME,
        "count_rust_outlook_ios_d_d_c9d53609039c33dd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c9d53609039c33dd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c9d53609039c33dd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c9d53609039c33dd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c9d53609039c33dd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c9d53609039c33dd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c9d53609039c33dd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c9d53609039c33dd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c9d53609039c33dd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c9d53609039c33dd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c9d53609039c33dd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c9d53609039c33dd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c9d53609039c33dd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c9d53609039c33dd)]
    fn reference_c9d53609039c33dd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c9d53609039c33dd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d18322bd10d8e4a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D18322BD10D8E4A4,
        GROUP_NAME,
        "count_pcre_bb10_1_200_version_d18322bd10d8e4a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d18322bd10d8e4a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d18322bd10d8e4a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d18322bd10d8e4a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d18322bd10d8e4a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d18322bd10d8e4a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d18322bd10d8e4a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d18322bd10d8e4a4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d18322bd10d8e4a4)]
    #[bench::space_run(args = (8usize), setup = setup_native_d18322bd10d8e4a4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d18322bd10d8e4a4)]
    #[bench::alternating(args = (10usize), setup = setup_native_d18322bd10d8e4a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d18322bd10d8e4a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d18322bd10d8e4a4)]
    fn native_d18322bd10d8e4a4(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d18322bd10d8e4a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d18322bd10d8e4a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D18322BD10D8E4A4,
        GROUP_NAME,
        "count_rust_bb10_1_200_version_d18322bd10d8e4a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d18322bd10d8e4a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d18322bd10d8e4a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d18322bd10d8e4a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d18322bd10d8e4a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d18322bd10d8e4a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d18322bd10d8e4a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d18322bd10d8e4a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d18322bd10d8e4a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d18322bd10d8e4a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d18322bd10d8e4a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d18322bd10d8e4a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d18322bd10d8e4a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d18322bd10d8e4a4)]
    fn rust_d18322bd10d8e4a4(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d18322bd10d8e4a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d18322bd10d8e4a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D18322BD10D8E4A4,
        GROUP_NAME,
        "count_rust_bb10_1_200_version_d18322bd10d8e4a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d18322bd10d8e4a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d18322bd10d8e4a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d18322bd10d8e4a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d18322bd10d8e4a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d18322bd10d8e4a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d18322bd10d8e4a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d18322bd10d8e4a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d18322bd10d8e4a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d18322bd10d8e4a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d18322bd10d8e4a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d18322bd10d8e4a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d18322bd10d8e4a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d18322bd10d8e4a4)]
    fn reference_d18322bd10d8e4a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d18322bd10d8e4a4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1cea2f48e59deacd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1CEA2F48E59DEACD,
        GROUP_NAME,
        "count_pcre_opera_1_100_opera_1cea2f48e59deacd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1cea2f48e59deacd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1cea2f48e59deacd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1cea2f48e59deacd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1cea2f48e59deacd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1cea2f48e59deacd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1cea2f48e59deacd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1cea2f48e59deacd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1cea2f48e59deacd)]
    #[bench::space_run(args = (8usize), setup = setup_native_1cea2f48e59deacd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1cea2f48e59deacd)]
    #[bench::alternating(args = (10usize), setup = setup_native_1cea2f48e59deacd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1cea2f48e59deacd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1cea2f48e59deacd)]
    fn native_1cea2f48e59deacd(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1cea2f48e59deacd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1cea2f48e59deacd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1CEA2F48E59DEACD,
        GROUP_NAME,
        "count_rust_opera_1_100_opera_1cea2f48e59deacd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1cea2f48e59deacd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1cea2f48e59deacd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1cea2f48e59deacd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1cea2f48e59deacd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1cea2f48e59deacd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1cea2f48e59deacd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1cea2f48e59deacd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1cea2f48e59deacd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1cea2f48e59deacd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1cea2f48e59deacd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1cea2f48e59deacd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1cea2f48e59deacd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1cea2f48e59deacd)]
    fn rust_1cea2f48e59deacd(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1cea2f48e59deacd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1cea2f48e59deacd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1CEA2F48E59DEACD,
        GROUP_NAME,
        "count_rust_opera_1_100_opera_1cea2f48e59deacd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1cea2f48e59deacd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1cea2f48e59deacd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1cea2f48e59deacd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1cea2f48e59deacd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1cea2f48e59deacd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1cea2f48e59deacd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1cea2f48e59deacd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1cea2f48e59deacd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1cea2f48e59deacd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1cea2f48e59deacd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1cea2f48e59deacd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1cea2f48e59deacd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1cea2f48e59deacd)]
    fn reference_1cea2f48e59deacd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1cea2f48e59deacd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5e57371f2330c425(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5E57371F2330C425,
        GROUP_NAME,
        "count_pcre_windows_phone_os_d_5e57371f2330c425"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5e57371f2330c425)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5e57371f2330c425)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5e57371f2330c425)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5e57371f2330c425)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5e57371f2330c425)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5e57371f2330c425)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5e57371f2330c425)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5e57371f2330c425)]
    #[bench::space_run(args = (8usize), setup = setup_native_5e57371f2330c425)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5e57371f2330c425)]
    #[bench::alternating(args = (10usize), setup = setup_native_5e57371f2330c425)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5e57371f2330c425)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5e57371f2330c425)]
    fn native_5e57371f2330c425(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5e57371f2330c425"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5e57371f2330c425(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5E57371F2330C425,
        GROUP_NAME,
        "count_rust_windows_phone_os_d_5e57371f2330c425"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5e57371f2330c425)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5e57371f2330c425)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5e57371f2330c425)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5e57371f2330c425)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5e57371f2330c425)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5e57371f2330c425)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5e57371f2330c425)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5e57371f2330c425)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5e57371f2330c425)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5e57371f2330c425)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5e57371f2330c425)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5e57371f2330c425)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5e57371f2330c425)]
    fn rust_5e57371f2330c425(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5e57371f2330c425"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5e57371f2330c425(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5E57371F2330C425,
        GROUP_NAME,
        "count_rust_windows_phone_os_d_5e57371f2330c425"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5e57371f2330c425)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5e57371f2330c425)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5e57371f2330c425)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5e57371f2330c425)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5e57371f2330c425)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5e57371f2330c425)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5e57371f2330c425)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5e57371f2330c425)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5e57371f2330c425)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5e57371f2330c425)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5e57371f2330c425)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5e57371f2330c425)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5e57371f2330c425)]
    fn reference_5e57371f2330c425(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5e57371f2330c425"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5505f14309714047(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5505F14309714047,
        GROUP_NAME,
        "count_rust_smart_tv_0_200_5505f14309714047"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5505f14309714047)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5505f14309714047)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5505f14309714047)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5505f14309714047)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5505f14309714047)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5505f14309714047)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5505f14309714047)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5505f14309714047)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5505f14309714047)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5505f14309714047)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5505f14309714047)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5505f14309714047)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5505f14309714047)]
    fn rust_5505f14309714047(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5505f14309714047"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5505f14309714047(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5505F14309714047,
        GROUP_NAME,
        "count_rust_smart_tv_0_200_5505f14309714047"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5505f14309714047)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5505f14309714047)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5505f14309714047)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5505f14309714047)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5505f14309714047)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5505f14309714047)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5505f14309714047)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5505f14309714047)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5505f14309714047)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5505f14309714047)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5505f14309714047)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5505f14309714047)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5505f14309714047)]
    fn reference_5505f14309714047(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5505f14309714047"
        );
        std::hint::black_box(result)
    }
    fn setup_native_18c17b8744e8f8cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_18C17B8744E8F8CC,
        GROUP_NAME,
        "count_pcre_topbuzz_com_mobilesrepublic_18c17b8744e8f8cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_18c17b8744e8f8cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_18c17b8744e8f8cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_18c17b8744e8f8cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_18c17b8744e8f8cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_18c17b8744e8f8cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_18c17b8744e8f8cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_18c17b8744e8f8cc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_18c17b8744e8f8cc)]
    #[bench::space_run(args = (8usize), setup = setup_native_18c17b8744e8f8cc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_18c17b8744e8f8cc)]
    #[bench::alternating(args = (10usize), setup = setup_native_18c17b8744e8f8cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_18c17b8744e8f8cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_18c17b8744e8f8cc)]
    fn native_18c17b8744e8f8cc(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_18c17b8744e8f8cc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_18c17b8744e8f8cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_18C17B8744E8F8CC,
        GROUP_NAME,
        "count_rust_topbuzz_com_mobilesrepublic_18c17b8744e8f8cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_18c17b8744e8f8cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_18c17b8744e8f8cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_18c17b8744e8f8cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_18c17b8744e8f8cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_18c17b8744e8f8cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_18c17b8744e8f8cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_18c17b8744e8f8cc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_18c17b8744e8f8cc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_18c17b8744e8f8cc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_18c17b8744e8f8cc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_18c17b8744e8f8cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_18c17b8744e8f8cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_18c17b8744e8f8cc)]
    fn rust_18c17b8744e8f8cc(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_18c17b8744e8f8cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_18c17b8744e8f8cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_18C17B8744E8F8CC,
        GROUP_NAME,
        "count_rust_topbuzz_com_mobilesrepublic_18c17b8744e8f8cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_18c17b8744e8f8cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_18c17b8744e8f8cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_18c17b8744e8f8cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_18c17b8744e8f8cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_18c17b8744e8f8cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_18c17b8744e8f8cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_18c17b8744e8f8cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_18c17b8744e8f8cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_18c17b8744e8f8cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_18c17b8744e8f8cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_18c17b8744e8f8cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_18c17b8744e8f8cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_18c17b8744e8f8cc)]
    fn reference_18c17b8744e8f8cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_18c17b8744e8f8cc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1e1084eddebe18de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1E1084EDDEBE18DE,
        GROUP_NAME,
        "count_pcre_topbuzz_com_topbuzz_videoen_1e1084eddebe18de"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1e1084eddebe18de)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1e1084eddebe18de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1e1084eddebe18de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1e1084eddebe18de)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1e1084eddebe18de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1e1084eddebe18de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1e1084eddebe18de)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1e1084eddebe18de)]
    #[bench::space_run(args = (8usize), setup = setup_native_1e1084eddebe18de)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1e1084eddebe18de)]
    #[bench::alternating(args = (10usize), setup = setup_native_1e1084eddebe18de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1e1084eddebe18de)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1e1084eddebe18de)]
    fn native_1e1084eddebe18de(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1e1084eddebe18de"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1e1084eddebe18de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1E1084EDDEBE18DE,
        GROUP_NAME,
        "count_rust_topbuzz_com_topbuzz_videoen_1e1084eddebe18de"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1e1084eddebe18de)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1e1084eddebe18de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1e1084eddebe18de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1e1084eddebe18de)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1e1084eddebe18de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1e1084eddebe18de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1e1084eddebe18de)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1e1084eddebe18de)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1e1084eddebe18de)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1e1084eddebe18de)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1e1084eddebe18de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1e1084eddebe18de)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1e1084eddebe18de)]
    fn rust_1e1084eddebe18de(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1e1084eddebe18de"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1e1084eddebe18de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1E1084EDDEBE18DE,
        GROUP_NAME,
        "count_rust_topbuzz_com_topbuzz_videoen_1e1084eddebe18de"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1e1084eddebe18de)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1e1084eddebe18de)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1e1084eddebe18de)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1e1084eddebe18de)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1e1084eddebe18de)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1e1084eddebe18de)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1e1084eddebe18de)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1e1084eddebe18de)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1e1084eddebe18de)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1e1084eddebe18de)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1e1084eddebe18de)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1e1084eddebe18de)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1e1084eddebe18de)]
    fn reference_1e1084eddebe18de(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1e1084eddebe18de"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4065f8d861efc681(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4065F8D861EFC681,
        GROUP_NAME,
        "count_pcre_topbuzz_com_alex_newsmaster_4065f8d861efc681"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4065f8d861efc681)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4065f8d861efc681)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4065f8d861efc681)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4065f8d861efc681)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4065f8d861efc681)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4065f8d861efc681)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4065f8d861efc681)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4065f8d861efc681)]
    #[bench::space_run(args = (8usize), setup = setup_native_4065f8d861efc681)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4065f8d861efc681)]
    #[bench::alternating(args = (10usize), setup = setup_native_4065f8d861efc681)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4065f8d861efc681)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4065f8d861efc681)]
    fn native_4065f8d861efc681(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4065f8d861efc681"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4065f8d861efc681(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4065F8D861EFC681,
        GROUP_NAME,
        "count_rust_topbuzz_com_alex_newsmaster_4065f8d861efc681"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4065f8d861efc681)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4065f8d861efc681)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4065f8d861efc681)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4065f8d861efc681)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4065f8d861efc681)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4065f8d861efc681)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4065f8d861efc681)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4065f8d861efc681)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4065f8d861efc681)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4065f8d861efc681)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4065f8d861efc681)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4065f8d861efc681)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4065f8d861efc681)]
    fn rust_4065f8d861efc681(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4065f8d861efc681"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4065f8d861efc681(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4065F8D861EFC681,
        GROUP_NAME,
        "count_rust_topbuzz_com_alex_newsmaster_4065f8d861efc681"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4065f8d861efc681)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4065f8d861efc681)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4065f8d861efc681)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4065f8d861efc681)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4065f8d861efc681)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4065f8d861efc681)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4065f8d861efc681)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4065f8d861efc681)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4065f8d861efc681)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4065f8d861efc681)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4065f8d861efc681)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4065f8d861efc681)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4065f8d861efc681)]
    fn reference_4065f8d861efc681(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4065f8d861efc681"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e25b2d7708281b60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E25B2D7708281B60,
        GROUP_NAME,
        "count_rust_a_z_a_z0_e25b2d7708281b60"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e25b2d7708281b60)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e25b2d7708281b60)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e25b2d7708281b60)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e25b2d7708281b60)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e25b2d7708281b60)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e25b2d7708281b60)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e25b2d7708281b60)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e25b2d7708281b60)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e25b2d7708281b60)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e25b2d7708281b60)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e25b2d7708281b60)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e25b2d7708281b60)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e25b2d7708281b60)]
    fn rust_e25b2d7708281b60(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e25b2d7708281b60"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e25b2d7708281b60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E25B2D7708281B60,
        GROUP_NAME,
        "count_rust_a_z_a_z0_e25b2d7708281b60"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e25b2d7708281b60)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e25b2d7708281b60)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e25b2d7708281b60)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e25b2d7708281b60)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e25b2d7708281b60)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e25b2d7708281b60)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e25b2d7708281b60)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e25b2d7708281b60)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e25b2d7708281b60)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e25b2d7708281b60)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e25b2d7708281b60)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e25b2d7708281b60)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e25b2d7708281b60)]
    fn reference_e25b2d7708281b60(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e25b2d7708281b60"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b347b8b51f6ac7b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_B347B8B51F6AC7B5, GROUP_NAME, "count_pcre_s_s_b347b8b51f6ac7b5")]
    #[bench::empty(args = (0usize), setup = setup_native_b347b8b51f6ac7b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b347b8b51f6ac7b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b347b8b51f6ac7b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b347b8b51f6ac7b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b347b8b51f6ac7b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b347b8b51f6ac7b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b347b8b51f6ac7b5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b347b8b51f6ac7b5)]
    #[bench::space_run(args = (8usize), setup = setup_native_b347b8b51f6ac7b5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b347b8b51f6ac7b5)]
    #[bench::alternating(args = (10usize), setup = setup_native_b347b8b51f6ac7b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b347b8b51f6ac7b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b347b8b51f6ac7b5)]
    fn native_b347b8b51f6ac7b5(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b347b8b51f6ac7b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b347b8b51f6ac7b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B347B8B51F6AC7B5, GROUP_NAME, "count_rust_s_s_b347b8b51f6ac7b5")]
    #[bench::empty(args = (0usize), setup = setup_rust_b347b8b51f6ac7b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b347b8b51f6ac7b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b347b8b51f6ac7b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b347b8b51f6ac7b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b347b8b51f6ac7b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b347b8b51f6ac7b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b347b8b51f6ac7b5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b347b8b51f6ac7b5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b347b8b51f6ac7b5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b347b8b51f6ac7b5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b347b8b51f6ac7b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b347b8b51f6ac7b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b347b8b51f6ac7b5)]
    fn rust_b347b8b51f6ac7b5(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b347b8b51f6ac7b5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b347b8b51f6ac7b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B347B8B51F6AC7B5,
        GROUP_NAME,
        "count_rust_s_s_b347b8b51f6ac7b5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b347b8b51f6ac7b5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b347b8b51f6ac7b5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b347b8b51f6ac7b5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b347b8b51f6ac7b5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b347b8b51f6ac7b5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b347b8b51f6ac7b5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b347b8b51f6ac7b5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b347b8b51f6ac7b5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b347b8b51f6ac7b5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b347b8b51f6ac7b5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b347b8b51f6ac7b5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b347b8b51f6ac7b5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b347b8b51f6ac7b5)]
    fn reference_b347b8b51f6ac7b5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b347b8b51f6ac7b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aa46bb6c2bfea353(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AA46BB6C2BFEA353,
        GROUP_NAME,
        "count_rust_i_trident_0_aa46bb6c2bfea353"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aa46bb6c2bfea353)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aa46bb6c2bfea353)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aa46bb6c2bfea353)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aa46bb6c2bfea353)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aa46bb6c2bfea353)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aa46bb6c2bfea353)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aa46bb6c2bfea353)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aa46bb6c2bfea353)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aa46bb6c2bfea353)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aa46bb6c2bfea353)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aa46bb6c2bfea353)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aa46bb6c2bfea353)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aa46bb6c2bfea353)]
    fn rust_aa46bb6c2bfea353(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aa46bb6c2bfea353"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aa46bb6c2bfea353(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AA46BB6C2BFEA353,
        GROUP_NAME,
        "count_rust_i_trident_0_aa46bb6c2bfea353"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aa46bb6c2bfea353)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aa46bb6c2bfea353)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aa46bb6c2bfea353)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aa46bb6c2bfea353)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aa46bb6c2bfea353)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aa46bb6c2bfea353)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aa46bb6c2bfea353)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aa46bb6c2bfea353)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aa46bb6c2bfea353)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aa46bb6c2bfea353)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aa46bb6c2bfea353)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aa46bb6c2bfea353)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aa46bb6c2bfea353)]
    fn reference_aa46bb6c2bfea353(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aa46bb6c2bfea353"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_52e23ba1832ec6a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_52E23BA1832EC6A3,
        GROUP_NAME,
        "count_rust_a_za_z_w_52e23ba1832ec6a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_52e23ba1832ec6a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_52e23ba1832ec6a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_52e23ba1832ec6a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_52e23ba1832ec6a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_52e23ba1832ec6a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_52e23ba1832ec6a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_52e23ba1832ec6a3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_52e23ba1832ec6a3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_52e23ba1832ec6a3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_52e23ba1832ec6a3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_52e23ba1832ec6a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_52e23ba1832ec6a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_52e23ba1832ec6a3)]
    fn rust_52e23ba1832ec6a3(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_52e23ba1832ec6a3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_52e23ba1832ec6a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_52E23BA1832EC6A3,
        GROUP_NAME,
        "count_rust_a_za_z_w_52e23ba1832ec6a3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_52e23ba1832ec6a3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_52e23ba1832ec6a3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_52e23ba1832ec6a3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_52e23ba1832ec6a3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_52e23ba1832ec6a3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_52e23ba1832ec6a3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_52e23ba1832ec6a3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_52e23ba1832ec6a3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_52e23ba1832ec6a3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_52e23ba1832ec6a3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_52e23ba1832ec6a3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_52e23ba1832ec6a3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_52e23ba1832ec6a3)]
    fn reference_52e23ba1832ec6a3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_52e23ba1832ec6a3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_495a193bf9cee1bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_495A193BF9CEE1BB,
        GROUP_NAME,
        "count_pcre_date_495a193bf9cee1bb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_495a193bf9cee1bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_495a193bf9cee1bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_495a193bf9cee1bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_495a193bf9cee1bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_495a193bf9cee1bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_495a193bf9cee1bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_495a193bf9cee1bb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_495a193bf9cee1bb)]
    #[bench::space_run(args = (8usize), setup = setup_native_495a193bf9cee1bb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_495a193bf9cee1bb)]
    #[bench::alternating(args = (10usize), setup = setup_native_495a193bf9cee1bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_495a193bf9cee1bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_495a193bf9cee1bb)]
    fn native_495a193bf9cee1bb(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_495a193bf9cee1bb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_495a193bf9cee1bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_495A193BF9CEE1BB, GROUP_NAME, "count_rust_date_495a193bf9cee1bb")]
    #[bench::empty(args = (0usize), setup = setup_rust_495a193bf9cee1bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_495a193bf9cee1bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_495a193bf9cee1bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_495a193bf9cee1bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_495a193bf9cee1bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_495a193bf9cee1bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_495a193bf9cee1bb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_495a193bf9cee1bb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_495a193bf9cee1bb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_495a193bf9cee1bb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_495a193bf9cee1bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_495a193bf9cee1bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_495a193bf9cee1bb)]
    fn rust_495a193bf9cee1bb(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_495a193bf9cee1bb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_495a193bf9cee1bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_495A193BF9CEE1BB,
        GROUP_NAME,
        "count_rust_date_495a193bf9cee1bb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_495a193bf9cee1bb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_495a193bf9cee1bb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_495a193bf9cee1bb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_495a193bf9cee1bb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_495a193bf9cee1bb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_495a193bf9cee1bb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_495a193bf9cee1bb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_495a193bf9cee1bb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_495a193bf9cee1bb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_495a193bf9cee1bb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_495a193bf9cee1bb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_495a193bf9cee1bb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_495a193bf9cee1bb)]
    fn reference_495a193bf9cee1bb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_495a193bf9cee1bb"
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
                criterion::BenchmarkId::new(NATIVE_CD21A57F974E88FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cd21a57f974e88ff(regime);
                    bencher.iter(|| native_cd21a57f974e88ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CD21A57F974E88FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cd21a57f974e88ff(regime);
                    bencher.iter(|| rust_cd21a57f974e88ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CD21A57F974E88FF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cd21a57f974e88ff(regime);
                    bencher.iter(|| reference_cd21a57f974e88ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_952455CAB002660A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_952455cab002660a(regime);
                    bencher.iter(|| native_952455cab002660a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_952455CAB002660A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_952455cab002660a(regime);
                    bencher.iter(|| rust_952455cab002660a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_952455CAB002660A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_952455cab002660a(regime);
                    bencher.iter(|| reference_952455cab002660a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ABDE2BA6B054D53F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_abde2ba6b054d53f(regime);
                    bencher.iter(|| native_abde2ba6b054d53f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ABDE2BA6B054D53F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_abde2ba6b054d53f(regime);
                    bencher.iter(|| rust_abde2ba6b054d53f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ABDE2BA6B054D53F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_abde2ba6b054d53f(regime);
                    bencher.iter(|| reference_abde2ba6b054d53f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_079C01727CA13712.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_079c01727ca13712(regime);
                    bencher.iter(|| native_079c01727ca13712(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_079C01727CA13712.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_079c01727ca13712(regime);
                    bencher.iter(|| rust_079c01727ca13712(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_079C01727CA13712.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_079c01727ca13712(regime);
                    bencher.iter(|| reference_079c01727ca13712(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3AA56607D5F15D6D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3aa56607d5f15d6d(regime);
                    bencher.iter(|| native_3aa56607d5f15d6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3AA56607D5F15D6D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3aa56607d5f15d6d(regime);
                    bencher.iter(|| rust_3aa56607d5f15d6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3AA56607D5F15D6D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3aa56607d5f15d6d(regime);
                    bencher.iter(|| reference_3aa56607d5f15d6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_27776F1F1EE69313.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_27776f1f1ee69313(regime);
                    bencher.iter(|| native_27776f1f1ee69313(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_27776F1F1EE69313.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_27776f1f1ee69313(regime);
                    bencher.iter(|| rust_27776f1f1ee69313(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_27776F1F1EE69313.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_27776f1f1ee69313(regime);
                    bencher.iter(|| reference_27776f1f1ee69313(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4FA65627B5311D66.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4fa65627b5311d66(regime);
                    bencher.iter(|| native_4fa65627b5311d66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4FA65627B5311D66.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4fa65627b5311d66(regime);
                    bencher.iter(|| rust_4fa65627b5311d66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4FA65627B5311D66.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4fa65627b5311d66(regime);
                    bencher.iter(|| reference_4fa65627b5311d66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_98B5F1A67BAD8647.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_98b5f1a67bad8647(regime);
                    bencher.iter(|| native_98b5f1a67bad8647(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_98B5F1A67BAD8647.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_98b5f1a67bad8647(regime);
                    bencher.iter(|| rust_98b5f1a67bad8647(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_98B5F1A67BAD8647.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_98b5f1a67bad8647(regime);
                    bencher.iter(|| reference_98b5f1a67bad8647(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_78279B792B363043.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_78279b792b363043(regime);
                    bencher.iter(|| rust_78279b792b363043(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_78279B792B363043.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_78279b792b363043(regime);
                    bencher.iter(|| reference_78279b792b363043(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_820EDAC49152B5BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_820edac49152b5ba(regime);
                    bencher.iter(|| rust_820edac49152b5ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_820EDAC49152B5BA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_820edac49152b5ba(regime);
                    bencher.iter(|| reference_820edac49152b5ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9F28103BB4B17960.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9f28103bb4b17960(regime);
                    bencher.iter(|| native_9f28103bb4b17960(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9F28103BB4B17960.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9f28103bb4b17960(regime);
                    bencher.iter(|| rust_9f28103bb4b17960(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9F28103BB4B17960.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9f28103bb4b17960(regime);
                    bencher.iter(|| reference_9f28103bb4b17960(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C9AA471AA6E6B1EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c9aa471aa6e6b1eb(regime);
                    bencher.iter(|| native_c9aa471aa6e6b1eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C9AA471AA6E6B1EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c9aa471aa6e6b1eb(regime);
                    bencher.iter(|| rust_c9aa471aa6e6b1eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C9AA471AA6E6B1EB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c9aa471aa6e6b1eb(regime);
                    bencher.iter(|| reference_c9aa471aa6e6b1eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BCC6C4B4BD6F32A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bcc6c4b4bd6f32a3(regime);
                    bencher.iter(|| rust_bcc6c4b4bd6f32a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BCC6C4B4BD6F32A3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bcc6c4b4bd6f32a3(regime);
                    bencher.iter(|| reference_bcc6c4b4bd6f32a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_79FD1EDDD2F53BB0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_79fd1eddd2f53bb0(regime);
                    bencher.iter(|| rust_79fd1eddd2f53bb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_79FD1EDDD2F53BB0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_79fd1eddd2f53bb0(regime);
                    bencher.iter(|| reference_79fd1eddd2f53bb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B5BAEADE41D80E7C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b5baeade41d80e7c(regime);
                    bencher.iter(|| native_b5baeade41d80e7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B5BAEADE41D80E7C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b5baeade41d80e7c(regime);
                    bencher.iter(|| rust_b5baeade41d80e7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B5BAEADE41D80E7C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b5baeade41d80e7c(regime);
                    bencher.iter(|| reference_b5baeade41d80e7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A66BE0B6034F9B7C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a66be0b6034f9b7c(regime);
                    bencher.iter(|| rust_a66be0b6034f9b7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A66BE0B6034F9B7C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a66be0b6034f9b7c(regime);
                    bencher.iter(|| reference_a66be0b6034f9b7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09A9FFD1D0620CF1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09a9ffd1d0620cf1(regime);
                    bencher.iter(|| rust_09a9ffd1d0620cf1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09A9FFD1D0620CF1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09a9ffd1d0620cf1(regime);
                    bencher.iter(|| reference_09a9ffd1d0620cf1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1EE5226F63F2B149.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1ee5226f63f2b149(regime);
                    bencher.iter(|| native_1ee5226f63f2b149(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1EE5226F63F2B149.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1ee5226f63f2b149(regime);
                    bencher.iter(|| rust_1ee5226f63f2b149(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1EE5226F63F2B149.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1ee5226f63f2b149(regime);
                    bencher.iter(|| reference_1ee5226f63f2b149(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_68ADBD5251FA8893.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_68adbd5251fa8893(regime);
                    bencher.iter(|| native_68adbd5251fa8893(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_68ADBD5251FA8893.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_68adbd5251fa8893(regime);
                    bencher.iter(|| rust_68adbd5251fa8893(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_68ADBD5251FA8893.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_68adbd5251fa8893(regime);
                    bencher.iter(|| reference_68adbd5251fa8893(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C9D53609039C33DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c9d53609039c33dd(regime);
                    bencher.iter(|| native_c9d53609039c33dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C9D53609039C33DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c9d53609039c33dd(regime);
                    bencher.iter(|| rust_c9d53609039c33dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C9D53609039C33DD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c9d53609039c33dd(regime);
                    bencher.iter(|| reference_c9d53609039c33dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D18322BD10D8E4A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d18322bd10d8e4a4(regime);
                    bencher.iter(|| native_d18322bd10d8e4a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D18322BD10D8E4A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d18322bd10d8e4a4(regime);
                    bencher.iter(|| rust_d18322bd10d8e4a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D18322BD10D8E4A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d18322bd10d8e4a4(regime);
                    bencher.iter(|| reference_d18322bd10d8e4a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1CEA2F48E59DEACD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1cea2f48e59deacd(regime);
                    bencher.iter(|| native_1cea2f48e59deacd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1CEA2F48E59DEACD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1cea2f48e59deacd(regime);
                    bencher.iter(|| rust_1cea2f48e59deacd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1CEA2F48E59DEACD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1cea2f48e59deacd(regime);
                    bencher.iter(|| reference_1cea2f48e59deacd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5E57371F2330C425.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5e57371f2330c425(regime);
                    bencher.iter(|| native_5e57371f2330c425(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5E57371F2330C425.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5e57371f2330c425(regime);
                    bencher.iter(|| rust_5e57371f2330c425(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5E57371F2330C425.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5e57371f2330c425(regime);
                    bencher.iter(|| reference_5e57371f2330c425(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5505F14309714047.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5505f14309714047(regime);
                    bencher.iter(|| rust_5505f14309714047(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5505F14309714047.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5505f14309714047(regime);
                    bencher.iter(|| reference_5505f14309714047(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_18C17B8744E8F8CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_18c17b8744e8f8cc(regime);
                    bencher.iter(|| native_18c17b8744e8f8cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_18C17B8744E8F8CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_18c17b8744e8f8cc(regime);
                    bencher.iter(|| rust_18c17b8744e8f8cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_18C17B8744E8F8CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_18c17b8744e8f8cc(regime);
                    bencher.iter(|| reference_18c17b8744e8f8cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1E1084EDDEBE18DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1e1084eddebe18de(regime);
                    bencher.iter(|| native_1e1084eddebe18de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1E1084EDDEBE18DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1e1084eddebe18de(regime);
                    bencher.iter(|| rust_1e1084eddebe18de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1E1084EDDEBE18DE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1e1084eddebe18de(regime);
                    bencher.iter(|| reference_1e1084eddebe18de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4065F8D861EFC681.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4065f8d861efc681(regime);
                    bencher.iter(|| native_4065f8d861efc681(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4065F8D861EFC681.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4065f8d861efc681(regime);
                    bencher.iter(|| rust_4065f8d861efc681(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4065F8D861EFC681.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4065f8d861efc681(regime);
                    bencher.iter(|| reference_4065f8d861efc681(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E25B2D7708281B60.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e25b2d7708281b60(regime);
                    bencher.iter(|| rust_e25b2d7708281b60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E25B2D7708281B60.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e25b2d7708281b60(regime);
                    bencher.iter(|| reference_e25b2d7708281b60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B347B8B51F6AC7B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b347b8b51f6ac7b5(regime);
                    bencher.iter(|| native_b347b8b51f6ac7b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B347B8B51F6AC7B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b347b8b51f6ac7b5(regime);
                    bencher.iter(|| rust_b347b8b51f6ac7b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B347B8B51F6AC7B5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b347b8b51f6ac7b5(regime);
                    bencher.iter(|| reference_b347b8b51f6ac7b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AA46BB6C2BFEA353.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aa46bb6c2bfea353(regime);
                    bencher.iter(|| rust_aa46bb6c2bfea353(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AA46BB6C2BFEA353.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aa46bb6c2bfea353(regime);
                    bencher.iter(|| reference_aa46bb6c2bfea353(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_52E23BA1832EC6A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_52e23ba1832ec6a3(regime);
                    bencher.iter(|| rust_52e23ba1832ec6a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_52E23BA1832EC6A3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_52e23ba1832ec6a3(regime);
                    bencher.iter(|| reference_52e23ba1832ec6a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_495A193BF9CEE1BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_495a193bf9cee1bb(regime);
                    bencher.iter(|| native_495a193bf9cee1bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_495A193BF9CEE1BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_495a193bf9cee1bb(regime);
                    bencher.iter(|| rust_495a193bf9cee1bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_495A193BF9CEE1BB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_495a193bf9cee1bb(regime);
                    bencher.iter(|| reference_495a193bf9cee1bb(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_CD21A57F974E88FF , RUST_CD21A57F974E88FF , REFERENCE_CD21A57F974E88FF , NATIVE_952455CAB002660A , RUST_952455CAB002660A , REFERENCE_952455CAB002660A , NATIVE_ABDE2BA6B054D53F , RUST_ABDE2BA6B054D53F , REFERENCE_ABDE2BA6B054D53F , NATIVE_079C01727CA13712 , RUST_079C01727CA13712 , REFERENCE_079C01727CA13712 , NATIVE_3AA56607D5F15D6D , RUST_3AA56607D5F15D6D , REFERENCE_3AA56607D5F15D6D , NATIVE_27776F1F1EE69313 , RUST_27776F1F1EE69313 , REFERENCE_27776F1F1EE69313 , NATIVE_4FA65627B5311D66 , RUST_4FA65627B5311D66 , REFERENCE_4FA65627B5311D66 , NATIVE_98B5F1A67BAD8647 , RUST_98B5F1A67BAD8647 , REFERENCE_98B5F1A67BAD8647 , RUST_78279B792B363043 , REFERENCE_78279B792B363043 , RUST_820EDAC49152B5BA , REFERENCE_820EDAC49152B5BA , NATIVE_9F28103BB4B17960 , RUST_9F28103BB4B17960 , REFERENCE_9F28103BB4B17960 , NATIVE_C9AA471AA6E6B1EB , RUST_C9AA471AA6E6B1EB , REFERENCE_C9AA471AA6E6B1EB , RUST_BCC6C4B4BD6F32A3 , REFERENCE_BCC6C4B4BD6F32A3 , RUST_79FD1EDDD2F53BB0 , REFERENCE_79FD1EDDD2F53BB0 , NATIVE_B5BAEADE41D80E7C , RUST_B5BAEADE41D80E7C , REFERENCE_B5BAEADE41D80E7C , RUST_A66BE0B6034F9B7C , REFERENCE_A66BE0B6034F9B7C , RUST_09A9FFD1D0620CF1 , REFERENCE_09A9FFD1D0620CF1 , NATIVE_1EE5226F63F2B149 , RUST_1EE5226F63F2B149 , REFERENCE_1EE5226F63F2B149 , NATIVE_68ADBD5251FA8893 , RUST_68ADBD5251FA8893 , REFERENCE_68ADBD5251FA8893 , NATIVE_C9D53609039C33DD , RUST_C9D53609039C33DD , REFERENCE_C9D53609039C33DD , NATIVE_D18322BD10D8E4A4 , RUST_D18322BD10D8E4A4 , REFERENCE_D18322BD10D8E4A4 , NATIVE_1CEA2F48E59DEACD , RUST_1CEA2F48E59DEACD , REFERENCE_1CEA2F48E59DEACD , NATIVE_5E57371F2330C425 , RUST_5E57371F2330C425 , REFERENCE_5E57371F2330C425 , RUST_5505F14309714047 , REFERENCE_5505F14309714047 , NATIVE_18C17B8744E8F8CC , RUST_18C17B8744E8F8CC , REFERENCE_18C17B8744E8F8CC , NATIVE_1E1084EDDEBE18DE , RUST_1E1084EDDEBE18DE , REFERENCE_1E1084EDDEBE18DE , NATIVE_4065F8D861EFC681 , RUST_4065F8D861EFC681 , REFERENCE_4065F8D861EFC681 , RUST_E25B2D7708281B60 , REFERENCE_E25B2D7708281B60 , NATIVE_B347B8B51F6AC7B5 , RUST_B347B8B51F6AC7B5 , REFERENCE_B347B8B51F6AC7B5 , RUST_AA46BB6C2BFEA353 , REFERENCE_AA46BB6C2BFEA353 , RUST_52E23BA1832EC6A3 , REFERENCE_52E23BA1832EC6A3 , NATIVE_495A193BF9CEE1BB , RUST_495A193BF9CEE1BB , REFERENCE_495A193BF9CEE1BB] , } , } ,);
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
