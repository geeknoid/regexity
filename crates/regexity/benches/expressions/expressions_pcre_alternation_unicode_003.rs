//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_unicode_003";
regexity::regex!(
    Native0,
    "(Ecosia) ios@(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(Ecosia) ios@(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "(GeoEvent Server) (\\d+)(?:\\.(\\d+)(?:\\.(\\d+)|)|)",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "(GeoEvent Server) (\\d+)(?:\\.(\\d+)(?:\\.(\\d+)|)|)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "(AnyConnect)\\/(\\d+)(?:\\.(\\d+)(?:\\.(\\d+)|)|)",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "(AnyConnect)\\/(\\d+)(?:\\.(\\d+)(?:\\.(\\d+)|)|)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "(Android): (\\d+)(?:\\.(\\d+)(?:\\.(\\d+)|)|);",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "(Android): (\\d+)(?:\\.(\\d+)(?:\\.(\\d+)|)|);",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "(VERTU) ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "(VERTU) ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "(Vodafone) (.{0,200}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "(Vodafone) (.{0,200}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "(CrOS) [a-z0-9_]+ (\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "(CrOS) [a-z0-9_]+ (\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "(HbbTV)/[0-9]+\\.[0-9]+\\.[0-9]+ \\([^;]{0,30}; ?(?:CUS:([^;]{0,200})|([^;]{1,200})) ?; ?([^;]{0,30})",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "(HbbTV)/[0-9]+\\.[0-9]+\\.[0-9]+ \\([^;]{0,30}; ?(?:CUS:([^;]{0,200})|([^;]{1,200})) ?; ?([^;]{0,30})",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "(Chrome)/\\d+\\.\\d+\\.\\d+\\.\\d+ .* QIHU 360(?:SEi18n|ENT)",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "(Chrome)/\\d+\\.\\d+\\.\\d+\\.\\d+ .* QIHU 360(?:SEi18n|ENT)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "(HbbTV)/1\\.1\\.1.{0,200}CE-HTML/1\\.\\d;(Vendor/|)(THOM[^;]{0,200}?)[;\\s].{0,30}(LF[^;]{1,200});?",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "(HbbTV)/1\\.1\\.1.{0,200}CE-HTML/1\\.\\d;(Vendor/|)(THOM[^;]{0,200}?)[;\\s].{0,30}(LF[^;]{1,200});?",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "(Opera)/9.80.{0,200}Version/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "(Opera)/9.80.{0,200}Version/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "(Firefox)-(?:\\d+\\.\\d+|)/(\\d+)\\.(\\d+)(b\\d+[a-z]*)",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "(Firefox)-(?:\\d+\\.\\d+|)/(\\d+)\\.(\\d+)(b\\d+[a-z]*)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "(Firefox)-(?:\\d+\\.\\d+|)/(\\d+)\\.(\\d+)(a\\d+[a-z]*)",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "(Firefox)-(?:\\d+\\.\\d+|)/(\\d+)\\.(\\d+)(a\\d+[a-z]*)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "(MQQBrowser/Mini)(?:(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)|)",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "(MQQBrowser/Mini)(?:(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)|)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "(Linux)(?:[ /](\\d+)\\.(\\d+)(?:\\.(\\d+)|)|)",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "(Linux)(?:[ /](\\d+)\\.(\\d+)(?:\\.(\\d+)|)|)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "(Linux Mint)(?:/(\\d+)|)", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "(Linux Mint)(?:/(\\d+)|)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "(ArcGIS Pro)(?: (\\d+)\\.(\\d+)\\.([^ ]+)|)",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "(ArcGIS Pro)(?: (\\d+)\\.(\\d+)\\.([^ ]+)|)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "(HeadlessChrome)(?:/(\\d+)\\.(\\d+)\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "(HeadlessChrome)(?:/(\\d+)\\.(\\d+)\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "(GoogleTV)(?: (\\d+)\\.(\\d+)(?:\\.(\\d+)|)|/[\\da-z]+)",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "(GoogleTV)(?: (\\d+)\\.(\\d+)(?:\\.(\\d+)|)|/[\\da-z]+)",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "(CFNetwork)(?:/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)|)",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "(CFNetwork)(?:/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)|)",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "(MQQBrowser)(?:/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)|)",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "(MQQBrowser)(?:/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)|)",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "(QQBrowser)(?:/(\\d+)(?:\\.(\\d+)\\.(\\d+)(?:\\.(\\d+)|)|)|)",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "(QQBrowser)(?:/(\\d+)(?:\\.(\\d+)\\.(\\d+)(?:\\.(\\d+)|)|)|)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "(Pinterest)(?: for Android(?: Tablet|)|)/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "(Pinterest)(?: for Android(?: Tablet|)|)/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "(Opera Mini)(?:/att|)/?(\\d+|)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "(Opera Mini)(?:/att|)/?(\\d+|)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "(HbbTV)(?:/1\\.1\\.1|) ?(?: \\(;;;;;\\)|); {0,2}CE-HTML(?:/1\\.\\d|); {0,2}([^ ]{1,30}) ([^;]{1,200});",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "(HbbTV)(?:/1\\.1\\.1|) ?(?: \\(;;;;;\\)|); {0,2}CE-HTML(?:/1\\.\\d|); {0,2}([^ ]{1,30}) ([^;]{1,200});",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "(Mandriva)(?: Linux|)/(?:[\\d.-]+m[a-z]{2}(\\d+).(\\d)|)",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "(Mandriva)(?: Linux|)/(?:[\\d.-]+m[a-z]{2}(\\d+).(\\d)|)",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "(Sony)(?:BDP\\/|\\/|)([^ /;\\)]+)[ /;\\)]",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "(Sony)(?:BDP\\/|\\/|)([^ /;\\)]+)[ /;\\)]",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "(CPU[ +]OS|iPhone[ +]OS|CPU[ +]iPhone)[ +]+(\\d+)[_\\.](\\d+)(?:[_\\.](\\d+)|).{0,100}Outlook-iOS-Android",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "(CPU[ +]OS|iPhone[ +]OS|CPU[ +]iPhone)[ +]+(\\d+)[_\\.](\\d+)(?:[_\\.](\\d+)|).{0,100}Outlook-iOS-Android",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "(CPU[ +]OS|iPhone[ +]OS|CPU[ +]iPhone|CPU IPhone OS|CPU iPad OS)[ +]+(\\d+)[_\\.](\\d+)(?:[_\\.](\\d+)|)",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "(CPU[ +]OS|iPhone[ +]OS|CPU[ +]iPhone|CPU IPhone OS|CPU iPad OS)[ +]+(\\d+)[_\\.](\\d+)(?:[_\\.](\\d+)|)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "(Black[bB]erry|BB10).{1,200}Version/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "(Black[bB]erry|BB10).{1,200}Version/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "(UC? ?Browser|UCWEB|UCMobile|U3)[ /]?(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "(UC? ?Browser|UCWEB|UCMobile|U3)[ /]?(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "(Twitter for (?:iPhone|iPad)|TwitterAndroid)(?:\\/(\\d+)\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "(Twitter for (?:iPhone|iPad)|TwitterAndroid)(?:\\/(\\d+)\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 1926usize,
        id: "55de3be146829e11",
        pattern: "(Ecosia) ios@(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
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
        index: 1960usize,
        id: "6fa5a6ff56a1172e",
        pattern: "(GeoEvent Server) (\\d+)(?:\\.(\\d+)(?:\\.(\\d+)|)|)",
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
        index: 1829usize,
        id: "8559dceac6679b71",
        pattern: "(AnyConnect)\\/(\\d+)(?:\\.(\\d+)(?:\\.(\\d+)|)|)",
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
        index: 1826usize,
        id: "c873fe5324b82eaa",
        pattern: "(Android): (\\d+)(?:\\.(\\d+)(?:\\.(\\d+)|)|);",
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
        index: 2224usize,
        id: "ee1abdad1d6dfcd7",
        pattern: "(VERTU) ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 2232usize,
        id: "10e96f138dc43d6b",
        pattern: "(Vodafone) (.{0,200}?)(?: Build|\\) AppleWebKit)",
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
        index: 1902usize,
        id: "1893400ebee9cd0b",
        pattern: "(CrOS) [a-z0-9_]+ (\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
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
        index: 1973usize,
        id: "aa96b7b1ff4cfd14",
        pattern: "(HbbTV)/[0-9]+\\.[0-9]+\\.[0-9]+ \\([^;]{0,30}; ?(?:CUS:([^;]{0,200})|([^;]{1,200})) ?; ?([^;]{0,30})",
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
        index: 1891usize,
        id: "27b4f58465cdacda",
        pattern: "(Chrome)/\\d+\\.\\d+\\.\\d+\\.\\d+ .* QIHU 360(?:SEi18n|ENT)",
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
        index: 1970usize,
        id: "c6185bff9cd137b6",
        pattern: "(HbbTV)/1\\.1\\.1.{0,200}CE-HTML/1\\.\\d;(Vendor/|)(THOM[^;]{0,200}?)[;\\s].{0,30}(LF[^;]{1,200});?",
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
        index: 2078usize,
        id: "9b7358e855461546",
        pattern: "(Opera)/9.80.{0,200}Version/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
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
        index: 1946usize,
        id: "1bc284a5bf0c5b01",
        pattern: "(Firefox)-(?:\\d+\\.\\d+|)/(\\d+)\\.(\\d+)(b\\d+[a-z]*)",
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
        index: 1945usize,
        id: "e150e225f980053c",
        pattern: "(Firefox)-(?:\\d+\\.\\d+|)/(\\d+)\\.(\\d+)(a\\d+[a-z]*)",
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
        index: 2020usize,
        id: "54b3f56d8a5a0239",
        pattern: "(MQQBrowser/Mini)(?:(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)|)",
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
        index: 2014usize,
        id: "43cd100cff1c2177",
        pattern: "(Linux)(?:[ /](\\d+)\\.(\\d+)(?:\\.(\\d+)|)|)",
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
        index: 2013usize,
        id: "5ae9aed6c8d08bf5",
        pattern: "(Linux Mint)(?:/(\\d+)|)",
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
        index: 1835usize,
        id: "9696cefb0594db34",
        pattern: "(ArcGIS Pro)(?: (\\d+)\\.(\\d+)\\.([^ ]+)|)",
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
        index: 1974usize,
        id: "cc0f5325bd04d93a",
        pattern: "(HeadlessChrome)(?:/(\\d+)\\.(\\d+)\\.(\\d+)|)",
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
        index: 1964usize,
        id: "e0e5313cd0f29c4f",
        pattern: "(GoogleTV)(?: (\\d+)\\.(\\d+)(?:\\.(\\d+)|)|/[\\da-z]+)",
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
        index: 1868usize,
        id: "d41a8249e8f8a28e",
        pattern: "(CFNetwork)(?:/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)|)",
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
        index: 2019usize,
        id: "432c8933ce98b4f8",
        pattern: "(MQQBrowser)(?:/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)|)",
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
        index: 2112usize,
        id: "d70aac37cad48f8f",
        pattern: "(QQBrowser)(?:/(\\d+)(?:\\.(\\d+)\\.(\\d+)(?:\\.(\\d+)|)|)|)",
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
        index: 2093usize,
        id: "b67df4cca4d8bd2f",
        pattern: "(Pinterest)(?: for Android(?: Tablet|)|)/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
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
        index: 2074usize,
        id: "d8932bd13ad030e2",
        pattern: "(Opera Mini)(?:/att|)/?(\\d+|)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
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
        index: 1967usize,
        id: "11223720027adae0",
        pattern: "(HbbTV)(?:/1\\.1\\.1|) ?(?: \\(;;;;;\\)|); {0,2}CE-HTML(?:/1\\.\\d|); {0,2}([^ ]{1,30}) ([^;]{1,200});",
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
        index: 2024usize,
        id: "29ab9293908aab5b",
        pattern: "(Mandriva)(?: Linux|)/(?:[\\d.-]+m[a-z]{2}(\\d+).(\\d)|)",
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
        index: 2168usize,
        id: "87ee0088f4f90d8d",
        pattern: "(Sony)(?:BDP\\/|\\/|)([^ /;\\)]+)[ /;\\)]",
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
        index: 1881usize,
        id: "df27b586c530e2cf",
        pattern: "(CPU[ +]OS|iPhone[ +]OS|CPU[ +]iPhone)[ +]+(\\d+)[_\\.](\\d+)(?:[_\\.](\\d+)|).{0,100}Outlook-iOS-Android",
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
        index: 1882usize,
        id: "ff90460924570554",
        pattern: "(CPU[ +]OS|iPhone[ +]OS|CPU[ +]iPhone|CPU IPhone OS|CPU iPad OS)[ +]+(\\d+)[_\\.](\\d+)(?:[_\\.](\\d+)|)",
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
        index: 1852usize,
        id: "995f485d7ff75bf6",
        pattern: "(Black[bB]erry|BB10).{1,200}Version/(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 2219usize,
        id: "c12cc2a1e68b6b7e",
        pattern: "(UC? ?Browser|UCWEB|UCMobile|U3)[ /]?(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 2202usize,
        id: "bbc601c453eb28c8",
        pattern: "(Twitter for (?:iPhone|iPad)|TwitterAndroid)(?:\\/(\\d+)\\.(\\d+)|)",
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
    fn setup_native_55de3be146829e11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_55DE3BE146829E11,
        GROUP_NAME,
        "count_pcre_ecosia_ios_d_d_55de3be146829e11"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_55de3be146829e11)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_55de3be146829e11)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_55de3be146829e11)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_55de3be146829e11)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_55de3be146829e11)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_55de3be146829e11)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_55de3be146829e11)]
    #[bench::zero_run(args = (7usize), setup = setup_native_55de3be146829e11)]
    #[bench::space_run(args = (8usize), setup = setup_native_55de3be146829e11)]
    #[bench::newline_run(args = (9usize), setup = setup_native_55de3be146829e11)]
    #[bench::alternating(args = (10usize), setup = setup_native_55de3be146829e11)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_55de3be146829e11)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_55de3be146829e11)]
    fn native_55de3be146829e11(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_55de3be146829e11"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_55de3be146829e11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_55DE3BE146829E11,
        GROUP_NAME,
        "count_rust_ecosia_ios_d_d_55de3be146829e11"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_55de3be146829e11)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_55de3be146829e11)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_55de3be146829e11)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_55de3be146829e11)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_55de3be146829e11)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_55de3be146829e11)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_55de3be146829e11)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_55de3be146829e11)]
    #[bench::space_run(args = (8usize), setup = setup_rust_55de3be146829e11)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_55de3be146829e11)]
    #[bench::alternating(args = (10usize), setup = setup_rust_55de3be146829e11)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_55de3be146829e11)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_55de3be146829e11)]
    fn rust_55de3be146829e11(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_55de3be146829e11"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_55de3be146829e11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_55DE3BE146829E11,
        GROUP_NAME,
        "count_rust_ecosia_ios_d_d_55de3be146829e11"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_55de3be146829e11)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_55de3be146829e11)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_55de3be146829e11)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_55de3be146829e11)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_55de3be146829e11)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_55de3be146829e11)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_55de3be146829e11)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_55de3be146829e11)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_55de3be146829e11)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_55de3be146829e11)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_55de3be146829e11)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_55de3be146829e11)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_55de3be146829e11)]
    fn reference_55de3be146829e11(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_55de3be146829e11"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6fa5a6ff56a1172e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6FA5A6FF56A1172E,
        GROUP_NAME,
        "count_pcre_geoevent_server_d_d_6fa5a6ff56a1172e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6fa5a6ff56a1172e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6fa5a6ff56a1172e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6fa5a6ff56a1172e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6fa5a6ff56a1172e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6fa5a6ff56a1172e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6fa5a6ff56a1172e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6fa5a6ff56a1172e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6fa5a6ff56a1172e)]
    #[bench::space_run(args = (8usize), setup = setup_native_6fa5a6ff56a1172e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6fa5a6ff56a1172e)]
    #[bench::alternating(args = (10usize), setup = setup_native_6fa5a6ff56a1172e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6fa5a6ff56a1172e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6fa5a6ff56a1172e)]
    fn native_6fa5a6ff56a1172e(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6fa5a6ff56a1172e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6fa5a6ff56a1172e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6FA5A6FF56A1172E,
        GROUP_NAME,
        "count_rust_geoevent_server_d_d_6fa5a6ff56a1172e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6fa5a6ff56a1172e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6fa5a6ff56a1172e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6fa5a6ff56a1172e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6fa5a6ff56a1172e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6fa5a6ff56a1172e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6fa5a6ff56a1172e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6fa5a6ff56a1172e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6fa5a6ff56a1172e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6fa5a6ff56a1172e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6fa5a6ff56a1172e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6fa5a6ff56a1172e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6fa5a6ff56a1172e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6fa5a6ff56a1172e)]
    fn rust_6fa5a6ff56a1172e(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6fa5a6ff56a1172e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6fa5a6ff56a1172e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6FA5A6FF56A1172E,
        GROUP_NAME,
        "count_rust_geoevent_server_d_d_6fa5a6ff56a1172e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6fa5a6ff56a1172e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6fa5a6ff56a1172e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6fa5a6ff56a1172e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6fa5a6ff56a1172e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6fa5a6ff56a1172e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6fa5a6ff56a1172e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6fa5a6ff56a1172e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6fa5a6ff56a1172e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6fa5a6ff56a1172e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6fa5a6ff56a1172e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6fa5a6ff56a1172e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6fa5a6ff56a1172e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6fa5a6ff56a1172e)]
    fn reference_6fa5a6ff56a1172e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6fa5a6ff56a1172e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8559dceac6679b71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8559DCEAC6679B71,
        GROUP_NAME,
        "count_pcre_anyconnect_d_d_d_8559dceac6679b71"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8559dceac6679b71)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8559dceac6679b71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8559dceac6679b71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8559dceac6679b71)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8559dceac6679b71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8559dceac6679b71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8559dceac6679b71)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8559dceac6679b71)]
    #[bench::space_run(args = (8usize), setup = setup_native_8559dceac6679b71)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8559dceac6679b71)]
    #[bench::alternating(args = (10usize), setup = setup_native_8559dceac6679b71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8559dceac6679b71)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8559dceac6679b71)]
    fn native_8559dceac6679b71(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8559dceac6679b71"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8559dceac6679b71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8559DCEAC6679B71,
        GROUP_NAME,
        "count_rust_anyconnect_d_d_d_8559dceac6679b71"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8559dceac6679b71)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8559dceac6679b71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8559dceac6679b71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8559dceac6679b71)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8559dceac6679b71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8559dceac6679b71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8559dceac6679b71)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8559dceac6679b71)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8559dceac6679b71)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8559dceac6679b71)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8559dceac6679b71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8559dceac6679b71)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8559dceac6679b71)]
    fn rust_8559dceac6679b71(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8559dceac6679b71"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8559dceac6679b71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8559DCEAC6679B71,
        GROUP_NAME,
        "count_rust_anyconnect_d_d_d_8559dceac6679b71"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8559dceac6679b71)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8559dceac6679b71)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8559dceac6679b71)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8559dceac6679b71)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8559dceac6679b71)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8559dceac6679b71)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8559dceac6679b71)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8559dceac6679b71)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8559dceac6679b71)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8559dceac6679b71)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8559dceac6679b71)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8559dceac6679b71)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8559dceac6679b71)]
    fn reference_8559dceac6679b71(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8559dceac6679b71"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c873fe5324b82eaa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C873FE5324B82EAA,
        GROUP_NAME,
        "count_pcre_android_d_d_d_c873fe5324b82eaa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c873fe5324b82eaa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c873fe5324b82eaa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c873fe5324b82eaa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c873fe5324b82eaa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c873fe5324b82eaa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c873fe5324b82eaa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c873fe5324b82eaa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c873fe5324b82eaa)]
    #[bench::space_run(args = (8usize), setup = setup_native_c873fe5324b82eaa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c873fe5324b82eaa)]
    #[bench::alternating(args = (10usize), setup = setup_native_c873fe5324b82eaa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c873fe5324b82eaa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c873fe5324b82eaa)]
    fn native_c873fe5324b82eaa(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c873fe5324b82eaa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c873fe5324b82eaa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C873FE5324B82EAA,
        GROUP_NAME,
        "count_rust_android_d_d_d_c873fe5324b82eaa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c873fe5324b82eaa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c873fe5324b82eaa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c873fe5324b82eaa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c873fe5324b82eaa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c873fe5324b82eaa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c873fe5324b82eaa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c873fe5324b82eaa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c873fe5324b82eaa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c873fe5324b82eaa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c873fe5324b82eaa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c873fe5324b82eaa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c873fe5324b82eaa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c873fe5324b82eaa)]
    fn rust_c873fe5324b82eaa(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c873fe5324b82eaa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c873fe5324b82eaa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C873FE5324B82EAA,
        GROUP_NAME,
        "count_rust_android_d_d_d_c873fe5324b82eaa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c873fe5324b82eaa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c873fe5324b82eaa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c873fe5324b82eaa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c873fe5324b82eaa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c873fe5324b82eaa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c873fe5324b82eaa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c873fe5324b82eaa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c873fe5324b82eaa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c873fe5324b82eaa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c873fe5324b82eaa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c873fe5324b82eaa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c873fe5324b82eaa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c873fe5324b82eaa)]
    fn reference_c873fe5324b82eaa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c873fe5324b82eaa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ee1abdad1d6dfcd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EE1ABDAD1D6DFCD7,
        GROUP_NAME,
        "count_pcre_vertu_1_100_build_ee1abdad1d6dfcd7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ee1abdad1d6dfcd7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ee1abdad1d6dfcd7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ee1abdad1d6dfcd7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ee1abdad1d6dfcd7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ee1abdad1d6dfcd7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ee1abdad1d6dfcd7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ee1abdad1d6dfcd7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ee1abdad1d6dfcd7)]
    #[bench::space_run(args = (8usize), setup = setup_native_ee1abdad1d6dfcd7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ee1abdad1d6dfcd7)]
    #[bench::alternating(args = (10usize), setup = setup_native_ee1abdad1d6dfcd7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ee1abdad1d6dfcd7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ee1abdad1d6dfcd7)]
    fn native_ee1abdad1d6dfcd7(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ee1abdad1d6dfcd7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ee1abdad1d6dfcd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EE1ABDAD1D6DFCD7,
        GROUP_NAME,
        "count_rust_vertu_1_100_build_ee1abdad1d6dfcd7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ee1abdad1d6dfcd7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ee1abdad1d6dfcd7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ee1abdad1d6dfcd7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ee1abdad1d6dfcd7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ee1abdad1d6dfcd7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ee1abdad1d6dfcd7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ee1abdad1d6dfcd7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ee1abdad1d6dfcd7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ee1abdad1d6dfcd7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ee1abdad1d6dfcd7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ee1abdad1d6dfcd7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ee1abdad1d6dfcd7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ee1abdad1d6dfcd7)]
    fn rust_ee1abdad1d6dfcd7(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ee1abdad1d6dfcd7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ee1abdad1d6dfcd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EE1ABDAD1D6DFCD7,
        GROUP_NAME,
        "count_rust_vertu_1_100_build_ee1abdad1d6dfcd7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ee1abdad1d6dfcd7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ee1abdad1d6dfcd7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ee1abdad1d6dfcd7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ee1abdad1d6dfcd7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ee1abdad1d6dfcd7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ee1abdad1d6dfcd7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ee1abdad1d6dfcd7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ee1abdad1d6dfcd7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ee1abdad1d6dfcd7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ee1abdad1d6dfcd7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ee1abdad1d6dfcd7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ee1abdad1d6dfcd7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ee1abdad1d6dfcd7)]
    fn reference_ee1abdad1d6dfcd7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ee1abdad1d6dfcd7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_10e96f138dc43d6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_10E96F138DC43D6B,
        GROUP_NAME,
        "count_pcre_vodafone_0_200_build_10e96f138dc43d6b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_10e96f138dc43d6b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_10e96f138dc43d6b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_10e96f138dc43d6b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_10e96f138dc43d6b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_10e96f138dc43d6b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_10e96f138dc43d6b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_10e96f138dc43d6b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_10e96f138dc43d6b)]
    #[bench::space_run(args = (8usize), setup = setup_native_10e96f138dc43d6b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_10e96f138dc43d6b)]
    #[bench::alternating(args = (10usize), setup = setup_native_10e96f138dc43d6b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_10e96f138dc43d6b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_10e96f138dc43d6b)]
    fn native_10e96f138dc43d6b(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_10e96f138dc43d6b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_10e96f138dc43d6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_10E96F138DC43D6B,
        GROUP_NAME,
        "count_rust_vodafone_0_200_build_10e96f138dc43d6b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_10e96f138dc43d6b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_10e96f138dc43d6b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_10e96f138dc43d6b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_10e96f138dc43d6b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_10e96f138dc43d6b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_10e96f138dc43d6b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_10e96f138dc43d6b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_10e96f138dc43d6b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_10e96f138dc43d6b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_10e96f138dc43d6b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_10e96f138dc43d6b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_10e96f138dc43d6b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_10e96f138dc43d6b)]
    fn rust_10e96f138dc43d6b(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_10e96f138dc43d6b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_10e96f138dc43d6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_10E96F138DC43D6B,
        GROUP_NAME,
        "count_rust_vodafone_0_200_build_10e96f138dc43d6b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_10e96f138dc43d6b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_10e96f138dc43d6b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_10e96f138dc43d6b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_10e96f138dc43d6b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_10e96f138dc43d6b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_10e96f138dc43d6b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_10e96f138dc43d6b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_10e96f138dc43d6b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_10e96f138dc43d6b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_10e96f138dc43d6b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_10e96f138dc43d6b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_10e96f138dc43d6b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_10e96f138dc43d6b)]
    fn reference_10e96f138dc43d6b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_10e96f138dc43d6b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1893400ebee9cd0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1893400EBEE9CD0B,
        GROUP_NAME,
        "count_pcre_cros_a_z0_9_1893400ebee9cd0b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1893400ebee9cd0b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1893400ebee9cd0b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1893400ebee9cd0b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1893400ebee9cd0b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1893400ebee9cd0b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1893400ebee9cd0b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1893400ebee9cd0b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1893400ebee9cd0b)]
    #[bench::space_run(args = (8usize), setup = setup_native_1893400ebee9cd0b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1893400ebee9cd0b)]
    #[bench::alternating(args = (10usize), setup = setup_native_1893400ebee9cd0b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1893400ebee9cd0b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1893400ebee9cd0b)]
    fn native_1893400ebee9cd0b(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1893400ebee9cd0b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1893400ebee9cd0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1893400EBEE9CD0B,
        GROUP_NAME,
        "count_rust_cros_a_z0_9_1893400ebee9cd0b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1893400ebee9cd0b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1893400ebee9cd0b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1893400ebee9cd0b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1893400ebee9cd0b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1893400ebee9cd0b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1893400ebee9cd0b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1893400ebee9cd0b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1893400ebee9cd0b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1893400ebee9cd0b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1893400ebee9cd0b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1893400ebee9cd0b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1893400ebee9cd0b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1893400ebee9cd0b)]
    fn rust_1893400ebee9cd0b(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1893400ebee9cd0b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1893400ebee9cd0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1893400EBEE9CD0B,
        GROUP_NAME,
        "count_rust_cros_a_z0_9_1893400ebee9cd0b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1893400ebee9cd0b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1893400ebee9cd0b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1893400ebee9cd0b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1893400ebee9cd0b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1893400ebee9cd0b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1893400ebee9cd0b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1893400ebee9cd0b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1893400ebee9cd0b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1893400ebee9cd0b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1893400ebee9cd0b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1893400ebee9cd0b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1893400ebee9cd0b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1893400ebee9cd0b)]
    fn reference_1893400ebee9cd0b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1893400ebee9cd0b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aa96b7b1ff4cfd14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AA96B7B1FF4CFD14,
        GROUP_NAME,
        "count_pcre_hbbtv_0_9_0_aa96b7b1ff4cfd14"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aa96b7b1ff4cfd14)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aa96b7b1ff4cfd14)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aa96b7b1ff4cfd14)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aa96b7b1ff4cfd14)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aa96b7b1ff4cfd14)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aa96b7b1ff4cfd14)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aa96b7b1ff4cfd14)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aa96b7b1ff4cfd14)]
    #[bench::space_run(args = (8usize), setup = setup_native_aa96b7b1ff4cfd14)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aa96b7b1ff4cfd14)]
    #[bench::alternating(args = (10usize), setup = setup_native_aa96b7b1ff4cfd14)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aa96b7b1ff4cfd14)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aa96b7b1ff4cfd14)]
    fn native_aa96b7b1ff4cfd14(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aa96b7b1ff4cfd14"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aa96b7b1ff4cfd14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AA96B7B1FF4CFD14,
        GROUP_NAME,
        "count_rust_hbbtv_0_9_0_aa96b7b1ff4cfd14"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aa96b7b1ff4cfd14)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aa96b7b1ff4cfd14)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aa96b7b1ff4cfd14)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aa96b7b1ff4cfd14)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aa96b7b1ff4cfd14)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aa96b7b1ff4cfd14)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aa96b7b1ff4cfd14)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aa96b7b1ff4cfd14)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aa96b7b1ff4cfd14)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aa96b7b1ff4cfd14)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aa96b7b1ff4cfd14)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aa96b7b1ff4cfd14)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aa96b7b1ff4cfd14)]
    fn rust_aa96b7b1ff4cfd14(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aa96b7b1ff4cfd14"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aa96b7b1ff4cfd14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AA96B7B1FF4CFD14,
        GROUP_NAME,
        "count_rust_hbbtv_0_9_0_aa96b7b1ff4cfd14"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aa96b7b1ff4cfd14)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aa96b7b1ff4cfd14)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aa96b7b1ff4cfd14)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aa96b7b1ff4cfd14)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aa96b7b1ff4cfd14)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aa96b7b1ff4cfd14)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aa96b7b1ff4cfd14)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aa96b7b1ff4cfd14)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aa96b7b1ff4cfd14)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aa96b7b1ff4cfd14)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aa96b7b1ff4cfd14)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aa96b7b1ff4cfd14)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aa96b7b1ff4cfd14)]
    fn reference_aa96b7b1ff4cfd14(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aa96b7b1ff4cfd14"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_27b4f58465cdacda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_27B4F58465CDACDA,
        GROUP_NAME,
        "count_rust_chrome_d_d_d_27b4f58465cdacda"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_27b4f58465cdacda)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_27b4f58465cdacda)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_27b4f58465cdacda)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_27b4f58465cdacda)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_27b4f58465cdacda)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_27b4f58465cdacda)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_27b4f58465cdacda)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_27b4f58465cdacda)]
    #[bench::space_run(args = (8usize), setup = setup_rust_27b4f58465cdacda)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_27b4f58465cdacda)]
    #[bench::alternating(args = (10usize), setup = setup_rust_27b4f58465cdacda)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_27b4f58465cdacda)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_27b4f58465cdacda)]
    fn rust_27b4f58465cdacda(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_27b4f58465cdacda"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_27b4f58465cdacda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_27B4F58465CDACDA,
        GROUP_NAME,
        "count_rust_chrome_d_d_d_27b4f58465cdacda"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_27b4f58465cdacda)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_27b4f58465cdacda)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_27b4f58465cdacda)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_27b4f58465cdacda)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_27b4f58465cdacda)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_27b4f58465cdacda)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_27b4f58465cdacda)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_27b4f58465cdacda)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_27b4f58465cdacda)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_27b4f58465cdacda)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_27b4f58465cdacda)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_27b4f58465cdacda)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_27b4f58465cdacda)]
    fn reference_27b4f58465cdacda(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_27b4f58465cdacda"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c6185bff9cd137b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C6185BFF9CD137B6,
        GROUP_NAME,
        "count_pcre_hbbtv_1_1_1_c6185bff9cd137b6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c6185bff9cd137b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c6185bff9cd137b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c6185bff9cd137b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c6185bff9cd137b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c6185bff9cd137b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c6185bff9cd137b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c6185bff9cd137b6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c6185bff9cd137b6)]
    #[bench::space_run(args = (8usize), setup = setup_native_c6185bff9cd137b6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c6185bff9cd137b6)]
    #[bench::alternating(args = (10usize), setup = setup_native_c6185bff9cd137b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c6185bff9cd137b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c6185bff9cd137b6)]
    fn native_c6185bff9cd137b6(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c6185bff9cd137b6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c6185bff9cd137b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C6185BFF9CD137B6,
        GROUP_NAME,
        "count_rust_hbbtv_1_1_1_c6185bff9cd137b6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c6185bff9cd137b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c6185bff9cd137b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c6185bff9cd137b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c6185bff9cd137b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c6185bff9cd137b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c6185bff9cd137b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c6185bff9cd137b6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c6185bff9cd137b6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c6185bff9cd137b6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c6185bff9cd137b6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c6185bff9cd137b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c6185bff9cd137b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c6185bff9cd137b6)]
    fn rust_c6185bff9cd137b6(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c6185bff9cd137b6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c6185bff9cd137b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C6185BFF9CD137B6,
        GROUP_NAME,
        "count_rust_hbbtv_1_1_1_c6185bff9cd137b6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c6185bff9cd137b6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c6185bff9cd137b6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c6185bff9cd137b6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c6185bff9cd137b6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c6185bff9cd137b6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c6185bff9cd137b6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c6185bff9cd137b6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c6185bff9cd137b6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c6185bff9cd137b6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c6185bff9cd137b6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c6185bff9cd137b6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c6185bff9cd137b6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c6185bff9cd137b6)]
    fn reference_c6185bff9cd137b6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c6185bff9cd137b6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9b7358e855461546(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9B7358E855461546,
        GROUP_NAME,
        "count_pcre_opera_9_80_0_9b7358e855461546"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9b7358e855461546)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9b7358e855461546)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9b7358e855461546)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9b7358e855461546)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9b7358e855461546)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9b7358e855461546)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9b7358e855461546)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9b7358e855461546)]
    #[bench::space_run(args = (8usize), setup = setup_native_9b7358e855461546)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9b7358e855461546)]
    #[bench::alternating(args = (10usize), setup = setup_native_9b7358e855461546)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9b7358e855461546)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9b7358e855461546)]
    fn native_9b7358e855461546(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9b7358e855461546"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9b7358e855461546(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9B7358E855461546,
        GROUP_NAME,
        "count_rust_opera_9_80_0_9b7358e855461546"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9b7358e855461546)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9b7358e855461546)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9b7358e855461546)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9b7358e855461546)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9b7358e855461546)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9b7358e855461546)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9b7358e855461546)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9b7358e855461546)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9b7358e855461546)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9b7358e855461546)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9b7358e855461546)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9b7358e855461546)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9b7358e855461546)]
    fn rust_9b7358e855461546(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9b7358e855461546"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9b7358e855461546(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9B7358E855461546,
        GROUP_NAME,
        "count_rust_opera_9_80_0_9b7358e855461546"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9b7358e855461546)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9b7358e855461546)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9b7358e855461546)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9b7358e855461546)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9b7358e855461546)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9b7358e855461546)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9b7358e855461546)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9b7358e855461546)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9b7358e855461546)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9b7358e855461546)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9b7358e855461546)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9b7358e855461546)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9b7358e855461546)]
    fn reference_9b7358e855461546(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9b7358e855461546"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1bc284a5bf0c5b01(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1BC284A5BF0C5B01,
        GROUP_NAME,
        "count_pcre_firefox_d_d_d_1bc284a5bf0c5b01"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1bc284a5bf0c5b01)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1bc284a5bf0c5b01)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1bc284a5bf0c5b01)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1bc284a5bf0c5b01)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1bc284a5bf0c5b01)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1bc284a5bf0c5b01)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1bc284a5bf0c5b01)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1bc284a5bf0c5b01)]
    #[bench::space_run(args = (8usize), setup = setup_native_1bc284a5bf0c5b01)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1bc284a5bf0c5b01)]
    #[bench::alternating(args = (10usize), setup = setup_native_1bc284a5bf0c5b01)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1bc284a5bf0c5b01)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1bc284a5bf0c5b01)]
    fn native_1bc284a5bf0c5b01(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1bc284a5bf0c5b01"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1bc284a5bf0c5b01(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1BC284A5BF0C5B01,
        GROUP_NAME,
        "count_rust_firefox_d_d_d_1bc284a5bf0c5b01"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1bc284a5bf0c5b01)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1bc284a5bf0c5b01)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1bc284a5bf0c5b01)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1bc284a5bf0c5b01)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1bc284a5bf0c5b01)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1bc284a5bf0c5b01)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1bc284a5bf0c5b01)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1bc284a5bf0c5b01)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1bc284a5bf0c5b01)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1bc284a5bf0c5b01)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1bc284a5bf0c5b01)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1bc284a5bf0c5b01)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1bc284a5bf0c5b01)]
    fn rust_1bc284a5bf0c5b01(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1bc284a5bf0c5b01"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1bc284a5bf0c5b01(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1BC284A5BF0C5B01,
        GROUP_NAME,
        "count_rust_firefox_d_d_d_1bc284a5bf0c5b01"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1bc284a5bf0c5b01)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1bc284a5bf0c5b01)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1bc284a5bf0c5b01)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1bc284a5bf0c5b01)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1bc284a5bf0c5b01)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1bc284a5bf0c5b01)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1bc284a5bf0c5b01)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1bc284a5bf0c5b01)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1bc284a5bf0c5b01)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1bc284a5bf0c5b01)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1bc284a5bf0c5b01)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1bc284a5bf0c5b01)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1bc284a5bf0c5b01)]
    fn reference_1bc284a5bf0c5b01(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1bc284a5bf0c5b01"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e150e225f980053c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E150E225F980053C,
        GROUP_NAME,
        "count_pcre_firefox_d_d_d_e150e225f980053c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e150e225f980053c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e150e225f980053c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e150e225f980053c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e150e225f980053c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e150e225f980053c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e150e225f980053c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e150e225f980053c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e150e225f980053c)]
    #[bench::space_run(args = (8usize), setup = setup_native_e150e225f980053c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e150e225f980053c)]
    #[bench::alternating(args = (10usize), setup = setup_native_e150e225f980053c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e150e225f980053c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e150e225f980053c)]
    fn native_e150e225f980053c(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e150e225f980053c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e150e225f980053c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E150E225F980053C,
        GROUP_NAME,
        "count_rust_firefox_d_d_d_e150e225f980053c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e150e225f980053c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e150e225f980053c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e150e225f980053c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e150e225f980053c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e150e225f980053c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e150e225f980053c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e150e225f980053c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e150e225f980053c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e150e225f980053c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e150e225f980053c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e150e225f980053c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e150e225f980053c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e150e225f980053c)]
    fn rust_e150e225f980053c(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e150e225f980053c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e150e225f980053c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E150E225F980053C,
        GROUP_NAME,
        "count_rust_firefox_d_d_d_e150e225f980053c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e150e225f980053c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e150e225f980053c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e150e225f980053c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e150e225f980053c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e150e225f980053c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e150e225f980053c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e150e225f980053c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e150e225f980053c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e150e225f980053c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e150e225f980053c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e150e225f980053c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e150e225f980053c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e150e225f980053c)]
    fn reference_e150e225f980053c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e150e225f980053c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_54b3f56d8a5a0239(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_54B3F56D8A5A0239,
        GROUP_NAME,
        "count_pcre_mqqbrowser_mini_d_d_54b3f56d8a5a0239"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_54b3f56d8a5a0239)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_54b3f56d8a5a0239)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_54b3f56d8a5a0239)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_54b3f56d8a5a0239)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_54b3f56d8a5a0239)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_54b3f56d8a5a0239)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_54b3f56d8a5a0239)]
    #[bench::zero_run(args = (7usize), setup = setup_native_54b3f56d8a5a0239)]
    #[bench::space_run(args = (8usize), setup = setup_native_54b3f56d8a5a0239)]
    #[bench::newline_run(args = (9usize), setup = setup_native_54b3f56d8a5a0239)]
    #[bench::alternating(args = (10usize), setup = setup_native_54b3f56d8a5a0239)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_54b3f56d8a5a0239)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_54b3f56d8a5a0239)]
    fn native_54b3f56d8a5a0239(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_54b3f56d8a5a0239"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_54b3f56d8a5a0239(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_54B3F56D8A5A0239,
        GROUP_NAME,
        "count_rust_mqqbrowser_mini_d_d_54b3f56d8a5a0239"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_54b3f56d8a5a0239)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_54b3f56d8a5a0239)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_54b3f56d8a5a0239)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_54b3f56d8a5a0239)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_54b3f56d8a5a0239)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_54b3f56d8a5a0239)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_54b3f56d8a5a0239)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_54b3f56d8a5a0239)]
    #[bench::space_run(args = (8usize), setup = setup_rust_54b3f56d8a5a0239)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_54b3f56d8a5a0239)]
    #[bench::alternating(args = (10usize), setup = setup_rust_54b3f56d8a5a0239)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_54b3f56d8a5a0239)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_54b3f56d8a5a0239)]
    fn rust_54b3f56d8a5a0239(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_54b3f56d8a5a0239"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_54b3f56d8a5a0239(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_54B3F56D8A5A0239,
        GROUP_NAME,
        "count_rust_mqqbrowser_mini_d_d_54b3f56d8a5a0239"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_54b3f56d8a5a0239)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_54b3f56d8a5a0239)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_54b3f56d8a5a0239)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_54b3f56d8a5a0239)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_54b3f56d8a5a0239)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_54b3f56d8a5a0239)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_54b3f56d8a5a0239)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_54b3f56d8a5a0239)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_54b3f56d8a5a0239)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_54b3f56d8a5a0239)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_54b3f56d8a5a0239)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_54b3f56d8a5a0239)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_54b3f56d8a5a0239)]
    fn reference_54b3f56d8a5a0239(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_54b3f56d8a5a0239"
        );
        std::hint::black_box(result)
    }
    fn setup_native_43cd100cff1c2177(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_43CD100CFF1C2177,
        GROUP_NAME,
        "count_pcre_linux_d_d_d_43cd100cff1c2177"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_43cd100cff1c2177)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_43cd100cff1c2177)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_43cd100cff1c2177)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_43cd100cff1c2177)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_43cd100cff1c2177)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_43cd100cff1c2177)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_43cd100cff1c2177)]
    #[bench::zero_run(args = (7usize), setup = setup_native_43cd100cff1c2177)]
    #[bench::space_run(args = (8usize), setup = setup_native_43cd100cff1c2177)]
    #[bench::newline_run(args = (9usize), setup = setup_native_43cd100cff1c2177)]
    #[bench::alternating(args = (10usize), setup = setup_native_43cd100cff1c2177)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_43cd100cff1c2177)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_43cd100cff1c2177)]
    fn native_43cd100cff1c2177(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_43cd100cff1c2177"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_43cd100cff1c2177(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_43CD100CFF1C2177,
        GROUP_NAME,
        "count_rust_linux_d_d_d_43cd100cff1c2177"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_43cd100cff1c2177)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_43cd100cff1c2177)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_43cd100cff1c2177)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_43cd100cff1c2177)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_43cd100cff1c2177)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_43cd100cff1c2177)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_43cd100cff1c2177)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_43cd100cff1c2177)]
    #[bench::space_run(args = (8usize), setup = setup_rust_43cd100cff1c2177)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_43cd100cff1c2177)]
    #[bench::alternating(args = (10usize), setup = setup_rust_43cd100cff1c2177)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_43cd100cff1c2177)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_43cd100cff1c2177)]
    fn rust_43cd100cff1c2177(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_43cd100cff1c2177"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_43cd100cff1c2177(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_43CD100CFF1C2177,
        GROUP_NAME,
        "count_rust_linux_d_d_d_43cd100cff1c2177"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_43cd100cff1c2177)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_43cd100cff1c2177)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_43cd100cff1c2177)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_43cd100cff1c2177)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_43cd100cff1c2177)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_43cd100cff1c2177)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_43cd100cff1c2177)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_43cd100cff1c2177)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_43cd100cff1c2177)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_43cd100cff1c2177)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_43cd100cff1c2177)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_43cd100cff1c2177)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_43cd100cff1c2177)]
    fn reference_43cd100cff1c2177(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_43cd100cff1c2177"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5ae9aed6c8d08bf5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5AE9AED6C8D08BF5,
        GROUP_NAME,
        "count_pcre_linux_mint_d_5ae9aed6c8d08bf5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5ae9aed6c8d08bf5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5ae9aed6c8d08bf5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5ae9aed6c8d08bf5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5ae9aed6c8d08bf5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5ae9aed6c8d08bf5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5ae9aed6c8d08bf5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5ae9aed6c8d08bf5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5ae9aed6c8d08bf5)]
    #[bench::space_run(args = (8usize), setup = setup_native_5ae9aed6c8d08bf5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5ae9aed6c8d08bf5)]
    #[bench::alternating(args = (10usize), setup = setup_native_5ae9aed6c8d08bf5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5ae9aed6c8d08bf5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5ae9aed6c8d08bf5)]
    fn native_5ae9aed6c8d08bf5(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5ae9aed6c8d08bf5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5ae9aed6c8d08bf5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5AE9AED6C8D08BF5,
        GROUP_NAME,
        "count_rust_linux_mint_d_5ae9aed6c8d08bf5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5ae9aed6c8d08bf5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5ae9aed6c8d08bf5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5ae9aed6c8d08bf5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5ae9aed6c8d08bf5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5ae9aed6c8d08bf5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5ae9aed6c8d08bf5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5ae9aed6c8d08bf5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5ae9aed6c8d08bf5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5ae9aed6c8d08bf5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5ae9aed6c8d08bf5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5ae9aed6c8d08bf5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5ae9aed6c8d08bf5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5ae9aed6c8d08bf5)]
    fn rust_5ae9aed6c8d08bf5(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5ae9aed6c8d08bf5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5ae9aed6c8d08bf5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5AE9AED6C8D08BF5,
        GROUP_NAME,
        "count_rust_linux_mint_d_5ae9aed6c8d08bf5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5ae9aed6c8d08bf5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5ae9aed6c8d08bf5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5ae9aed6c8d08bf5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5ae9aed6c8d08bf5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5ae9aed6c8d08bf5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5ae9aed6c8d08bf5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5ae9aed6c8d08bf5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5ae9aed6c8d08bf5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5ae9aed6c8d08bf5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5ae9aed6c8d08bf5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5ae9aed6c8d08bf5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5ae9aed6c8d08bf5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5ae9aed6c8d08bf5)]
    fn reference_5ae9aed6c8d08bf5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5ae9aed6c8d08bf5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9696cefb0594db34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9696CEFB0594DB34,
        GROUP_NAME,
        "count_pcre_arcgis_pro_d_d_9696cefb0594db34"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9696cefb0594db34)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9696cefb0594db34)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9696cefb0594db34)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9696cefb0594db34)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9696cefb0594db34)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9696cefb0594db34)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9696cefb0594db34)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9696cefb0594db34)]
    #[bench::space_run(args = (8usize), setup = setup_native_9696cefb0594db34)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9696cefb0594db34)]
    #[bench::alternating(args = (10usize), setup = setup_native_9696cefb0594db34)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9696cefb0594db34)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9696cefb0594db34)]
    fn native_9696cefb0594db34(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9696cefb0594db34"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9696cefb0594db34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9696CEFB0594DB34,
        GROUP_NAME,
        "count_rust_arcgis_pro_d_d_9696cefb0594db34"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9696cefb0594db34)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9696cefb0594db34)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9696cefb0594db34)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9696cefb0594db34)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9696cefb0594db34)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9696cefb0594db34)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9696cefb0594db34)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9696cefb0594db34)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9696cefb0594db34)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9696cefb0594db34)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9696cefb0594db34)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9696cefb0594db34)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9696cefb0594db34)]
    fn rust_9696cefb0594db34(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9696cefb0594db34"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9696cefb0594db34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9696CEFB0594DB34,
        GROUP_NAME,
        "count_rust_arcgis_pro_d_d_9696cefb0594db34"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9696cefb0594db34)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9696cefb0594db34)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9696cefb0594db34)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9696cefb0594db34)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9696cefb0594db34)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9696cefb0594db34)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9696cefb0594db34)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9696cefb0594db34)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9696cefb0594db34)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9696cefb0594db34)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9696cefb0594db34)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9696cefb0594db34)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9696cefb0594db34)]
    fn reference_9696cefb0594db34(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9696cefb0594db34"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cc0f5325bd04d93a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CC0F5325BD04D93A,
        GROUP_NAME,
        "count_pcre_headlesschrome_d_d_d_cc0f5325bd04d93a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cc0f5325bd04d93a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cc0f5325bd04d93a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cc0f5325bd04d93a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cc0f5325bd04d93a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cc0f5325bd04d93a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cc0f5325bd04d93a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cc0f5325bd04d93a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cc0f5325bd04d93a)]
    #[bench::space_run(args = (8usize), setup = setup_native_cc0f5325bd04d93a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cc0f5325bd04d93a)]
    #[bench::alternating(args = (10usize), setup = setup_native_cc0f5325bd04d93a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cc0f5325bd04d93a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cc0f5325bd04d93a)]
    fn native_cc0f5325bd04d93a(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cc0f5325bd04d93a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc0f5325bd04d93a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CC0F5325BD04D93A,
        GROUP_NAME,
        "count_rust_headlesschrome_d_d_d_cc0f5325bd04d93a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cc0f5325bd04d93a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc0f5325bd04d93a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc0f5325bd04d93a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc0f5325bd04d93a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc0f5325bd04d93a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc0f5325bd04d93a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc0f5325bd04d93a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc0f5325bd04d93a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc0f5325bd04d93a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc0f5325bd04d93a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc0f5325bd04d93a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc0f5325bd04d93a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc0f5325bd04d93a)]
    fn rust_cc0f5325bd04d93a(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc0f5325bd04d93a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc0f5325bd04d93a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC0F5325BD04D93A,
        GROUP_NAME,
        "count_rust_headlesschrome_d_d_d_cc0f5325bd04d93a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc0f5325bd04d93a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc0f5325bd04d93a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc0f5325bd04d93a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc0f5325bd04d93a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc0f5325bd04d93a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc0f5325bd04d93a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc0f5325bd04d93a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc0f5325bd04d93a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc0f5325bd04d93a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc0f5325bd04d93a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc0f5325bd04d93a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc0f5325bd04d93a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc0f5325bd04d93a)]
    fn reference_cc0f5325bd04d93a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc0f5325bd04d93a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e0e5313cd0f29c4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E0E5313CD0F29C4F,
        GROUP_NAME,
        "count_pcre_googletv_d_d_d_e0e5313cd0f29c4f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e0e5313cd0f29c4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e0e5313cd0f29c4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e0e5313cd0f29c4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e0e5313cd0f29c4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e0e5313cd0f29c4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e0e5313cd0f29c4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e0e5313cd0f29c4f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e0e5313cd0f29c4f)]
    #[bench::space_run(args = (8usize), setup = setup_native_e0e5313cd0f29c4f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e0e5313cd0f29c4f)]
    #[bench::alternating(args = (10usize), setup = setup_native_e0e5313cd0f29c4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e0e5313cd0f29c4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e0e5313cd0f29c4f)]
    fn native_e0e5313cd0f29c4f(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e0e5313cd0f29c4f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e0e5313cd0f29c4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E0E5313CD0F29C4F,
        GROUP_NAME,
        "count_rust_googletv_d_d_d_e0e5313cd0f29c4f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e0e5313cd0f29c4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e0e5313cd0f29c4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e0e5313cd0f29c4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e0e5313cd0f29c4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e0e5313cd0f29c4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e0e5313cd0f29c4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e0e5313cd0f29c4f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e0e5313cd0f29c4f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e0e5313cd0f29c4f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e0e5313cd0f29c4f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e0e5313cd0f29c4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e0e5313cd0f29c4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e0e5313cd0f29c4f)]
    fn rust_e0e5313cd0f29c4f(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e0e5313cd0f29c4f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e0e5313cd0f29c4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E0E5313CD0F29C4F,
        GROUP_NAME,
        "count_rust_googletv_d_d_d_e0e5313cd0f29c4f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e0e5313cd0f29c4f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e0e5313cd0f29c4f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e0e5313cd0f29c4f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e0e5313cd0f29c4f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e0e5313cd0f29c4f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e0e5313cd0f29c4f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e0e5313cd0f29c4f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e0e5313cd0f29c4f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e0e5313cd0f29c4f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e0e5313cd0f29c4f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e0e5313cd0f29c4f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e0e5313cd0f29c4f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e0e5313cd0f29c4f)]
    fn reference_e0e5313cd0f29c4f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e0e5313cd0f29c4f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d41a8249e8f8a28e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D41A8249E8F8A28E,
        GROUP_NAME,
        "count_pcre_cfnetwork_d_d_d_d41a8249e8f8a28e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d41a8249e8f8a28e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d41a8249e8f8a28e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d41a8249e8f8a28e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d41a8249e8f8a28e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d41a8249e8f8a28e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d41a8249e8f8a28e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d41a8249e8f8a28e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d41a8249e8f8a28e)]
    #[bench::space_run(args = (8usize), setup = setup_native_d41a8249e8f8a28e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d41a8249e8f8a28e)]
    #[bench::alternating(args = (10usize), setup = setup_native_d41a8249e8f8a28e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d41a8249e8f8a28e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d41a8249e8f8a28e)]
    fn native_d41a8249e8f8a28e(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d41a8249e8f8a28e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d41a8249e8f8a28e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D41A8249E8F8A28E,
        GROUP_NAME,
        "count_rust_cfnetwork_d_d_d_d41a8249e8f8a28e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d41a8249e8f8a28e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d41a8249e8f8a28e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d41a8249e8f8a28e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d41a8249e8f8a28e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d41a8249e8f8a28e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d41a8249e8f8a28e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d41a8249e8f8a28e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d41a8249e8f8a28e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d41a8249e8f8a28e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d41a8249e8f8a28e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d41a8249e8f8a28e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d41a8249e8f8a28e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d41a8249e8f8a28e)]
    fn rust_d41a8249e8f8a28e(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d41a8249e8f8a28e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d41a8249e8f8a28e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D41A8249E8F8A28E,
        GROUP_NAME,
        "count_rust_cfnetwork_d_d_d_d41a8249e8f8a28e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d41a8249e8f8a28e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d41a8249e8f8a28e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d41a8249e8f8a28e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d41a8249e8f8a28e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d41a8249e8f8a28e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d41a8249e8f8a28e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d41a8249e8f8a28e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d41a8249e8f8a28e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d41a8249e8f8a28e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d41a8249e8f8a28e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d41a8249e8f8a28e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d41a8249e8f8a28e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d41a8249e8f8a28e)]
    fn reference_d41a8249e8f8a28e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d41a8249e8f8a28e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_432c8933ce98b4f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_432C8933CE98B4F8,
        GROUP_NAME,
        "count_pcre_mqqbrowser_d_d_d_432c8933ce98b4f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_432c8933ce98b4f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_432c8933ce98b4f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_432c8933ce98b4f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_432c8933ce98b4f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_432c8933ce98b4f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_432c8933ce98b4f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_432c8933ce98b4f8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_432c8933ce98b4f8)]
    #[bench::space_run(args = (8usize), setup = setup_native_432c8933ce98b4f8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_432c8933ce98b4f8)]
    #[bench::alternating(args = (10usize), setup = setup_native_432c8933ce98b4f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_432c8933ce98b4f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_432c8933ce98b4f8)]
    fn native_432c8933ce98b4f8(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_432c8933ce98b4f8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_432c8933ce98b4f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_432C8933CE98B4F8,
        GROUP_NAME,
        "count_rust_mqqbrowser_d_d_d_432c8933ce98b4f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_432c8933ce98b4f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_432c8933ce98b4f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_432c8933ce98b4f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_432c8933ce98b4f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_432c8933ce98b4f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_432c8933ce98b4f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_432c8933ce98b4f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_432c8933ce98b4f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_432c8933ce98b4f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_432c8933ce98b4f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_432c8933ce98b4f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_432c8933ce98b4f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_432c8933ce98b4f8)]
    fn rust_432c8933ce98b4f8(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_432c8933ce98b4f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_432c8933ce98b4f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_432C8933CE98B4F8,
        GROUP_NAME,
        "count_rust_mqqbrowser_d_d_d_432c8933ce98b4f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_432c8933ce98b4f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_432c8933ce98b4f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_432c8933ce98b4f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_432c8933ce98b4f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_432c8933ce98b4f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_432c8933ce98b4f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_432c8933ce98b4f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_432c8933ce98b4f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_432c8933ce98b4f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_432c8933ce98b4f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_432c8933ce98b4f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_432c8933ce98b4f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_432c8933ce98b4f8)]
    fn reference_432c8933ce98b4f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_432c8933ce98b4f8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d70aac37cad48f8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D70AAC37CAD48F8F,
        GROUP_NAME,
        "count_pcre_qqbrowser_d_d_d_d70aac37cad48f8f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d70aac37cad48f8f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d70aac37cad48f8f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d70aac37cad48f8f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d70aac37cad48f8f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d70aac37cad48f8f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d70aac37cad48f8f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d70aac37cad48f8f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d70aac37cad48f8f)]
    #[bench::space_run(args = (8usize), setup = setup_native_d70aac37cad48f8f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d70aac37cad48f8f)]
    #[bench::alternating(args = (10usize), setup = setup_native_d70aac37cad48f8f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d70aac37cad48f8f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d70aac37cad48f8f)]
    fn native_d70aac37cad48f8f(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d70aac37cad48f8f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d70aac37cad48f8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D70AAC37CAD48F8F,
        GROUP_NAME,
        "count_rust_qqbrowser_d_d_d_d70aac37cad48f8f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d70aac37cad48f8f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d70aac37cad48f8f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d70aac37cad48f8f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d70aac37cad48f8f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d70aac37cad48f8f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d70aac37cad48f8f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d70aac37cad48f8f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d70aac37cad48f8f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d70aac37cad48f8f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d70aac37cad48f8f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d70aac37cad48f8f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d70aac37cad48f8f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d70aac37cad48f8f)]
    fn rust_d70aac37cad48f8f(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d70aac37cad48f8f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d70aac37cad48f8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D70AAC37CAD48F8F,
        GROUP_NAME,
        "count_rust_qqbrowser_d_d_d_d70aac37cad48f8f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d70aac37cad48f8f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d70aac37cad48f8f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d70aac37cad48f8f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d70aac37cad48f8f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d70aac37cad48f8f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d70aac37cad48f8f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d70aac37cad48f8f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d70aac37cad48f8f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d70aac37cad48f8f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d70aac37cad48f8f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d70aac37cad48f8f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d70aac37cad48f8f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d70aac37cad48f8f)]
    fn reference_d70aac37cad48f8f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d70aac37cad48f8f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b67df4cca4d8bd2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B67DF4CCA4D8BD2F,
        GROUP_NAME,
        "count_pcre_pinterest_for_android_tablet_b67df4cca4d8bd2f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b67df4cca4d8bd2f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b67df4cca4d8bd2f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b67df4cca4d8bd2f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b67df4cca4d8bd2f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b67df4cca4d8bd2f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b67df4cca4d8bd2f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b67df4cca4d8bd2f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b67df4cca4d8bd2f)]
    #[bench::space_run(args = (8usize), setup = setup_native_b67df4cca4d8bd2f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b67df4cca4d8bd2f)]
    #[bench::alternating(args = (10usize), setup = setup_native_b67df4cca4d8bd2f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b67df4cca4d8bd2f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b67df4cca4d8bd2f)]
    fn native_b67df4cca4d8bd2f(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b67df4cca4d8bd2f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b67df4cca4d8bd2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B67DF4CCA4D8BD2F,
        GROUP_NAME,
        "count_rust_pinterest_for_android_tablet_b67df4cca4d8bd2f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b67df4cca4d8bd2f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b67df4cca4d8bd2f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b67df4cca4d8bd2f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b67df4cca4d8bd2f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b67df4cca4d8bd2f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b67df4cca4d8bd2f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b67df4cca4d8bd2f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b67df4cca4d8bd2f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b67df4cca4d8bd2f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b67df4cca4d8bd2f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b67df4cca4d8bd2f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b67df4cca4d8bd2f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b67df4cca4d8bd2f)]
    fn rust_b67df4cca4d8bd2f(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b67df4cca4d8bd2f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b67df4cca4d8bd2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B67DF4CCA4D8BD2F,
        GROUP_NAME,
        "count_rust_pinterest_for_android_tablet_b67df4cca4d8bd2f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b67df4cca4d8bd2f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b67df4cca4d8bd2f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b67df4cca4d8bd2f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b67df4cca4d8bd2f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b67df4cca4d8bd2f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b67df4cca4d8bd2f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b67df4cca4d8bd2f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b67df4cca4d8bd2f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b67df4cca4d8bd2f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b67df4cca4d8bd2f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b67df4cca4d8bd2f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b67df4cca4d8bd2f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b67df4cca4d8bd2f)]
    fn reference_b67df4cca4d8bd2f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b67df4cca4d8bd2f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d8932bd13ad030e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D8932BD13AD030E2,
        GROUP_NAME,
        "count_pcre_opera_mini_att_d_d8932bd13ad030e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d8932bd13ad030e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d8932bd13ad030e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d8932bd13ad030e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d8932bd13ad030e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d8932bd13ad030e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d8932bd13ad030e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d8932bd13ad030e2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d8932bd13ad030e2)]
    #[bench::space_run(args = (8usize), setup = setup_native_d8932bd13ad030e2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d8932bd13ad030e2)]
    #[bench::alternating(args = (10usize), setup = setup_native_d8932bd13ad030e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d8932bd13ad030e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d8932bd13ad030e2)]
    fn native_d8932bd13ad030e2(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d8932bd13ad030e2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d8932bd13ad030e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D8932BD13AD030E2,
        GROUP_NAME,
        "count_rust_opera_mini_att_d_d8932bd13ad030e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d8932bd13ad030e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d8932bd13ad030e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d8932bd13ad030e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d8932bd13ad030e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d8932bd13ad030e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d8932bd13ad030e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d8932bd13ad030e2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d8932bd13ad030e2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d8932bd13ad030e2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d8932bd13ad030e2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d8932bd13ad030e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d8932bd13ad030e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d8932bd13ad030e2)]
    fn rust_d8932bd13ad030e2(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d8932bd13ad030e2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d8932bd13ad030e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D8932BD13AD030E2,
        GROUP_NAME,
        "count_rust_opera_mini_att_d_d8932bd13ad030e2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d8932bd13ad030e2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d8932bd13ad030e2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d8932bd13ad030e2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d8932bd13ad030e2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d8932bd13ad030e2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d8932bd13ad030e2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d8932bd13ad030e2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d8932bd13ad030e2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d8932bd13ad030e2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d8932bd13ad030e2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d8932bd13ad030e2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d8932bd13ad030e2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d8932bd13ad030e2)]
    fn reference_d8932bd13ad030e2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d8932bd13ad030e2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_11223720027adae0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_11223720027ADAE0,
        GROUP_NAME,
        "count_pcre_hbbtv_1_1_1_11223720027adae0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_11223720027adae0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_11223720027adae0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_11223720027adae0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_11223720027adae0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_11223720027adae0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_11223720027adae0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_11223720027adae0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_11223720027adae0)]
    #[bench::space_run(args = (8usize), setup = setup_native_11223720027adae0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_11223720027adae0)]
    #[bench::alternating(args = (10usize), setup = setup_native_11223720027adae0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_11223720027adae0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_11223720027adae0)]
    fn native_11223720027adae0(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_11223720027adae0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_11223720027adae0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_11223720027ADAE0,
        GROUP_NAME,
        "count_rust_hbbtv_1_1_1_11223720027adae0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_11223720027adae0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_11223720027adae0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_11223720027adae0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_11223720027adae0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_11223720027adae0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_11223720027adae0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_11223720027adae0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_11223720027adae0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_11223720027adae0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_11223720027adae0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_11223720027adae0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_11223720027adae0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_11223720027adae0)]
    fn rust_11223720027adae0(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_11223720027adae0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_11223720027adae0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_11223720027ADAE0,
        GROUP_NAME,
        "count_rust_hbbtv_1_1_1_11223720027adae0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_11223720027adae0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_11223720027adae0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_11223720027adae0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_11223720027adae0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_11223720027adae0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_11223720027adae0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_11223720027adae0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_11223720027adae0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_11223720027adae0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_11223720027adae0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_11223720027adae0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_11223720027adae0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_11223720027adae0)]
    fn reference_11223720027adae0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_11223720027adae0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_29ab9293908aab5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_29AB9293908AAB5B,
        GROUP_NAME,
        "count_pcre_mandriva_linux_d_m_29ab9293908aab5b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_29ab9293908aab5b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_29ab9293908aab5b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_29ab9293908aab5b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_29ab9293908aab5b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_29ab9293908aab5b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_29ab9293908aab5b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_29ab9293908aab5b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_29ab9293908aab5b)]
    #[bench::space_run(args = (8usize), setup = setup_native_29ab9293908aab5b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_29ab9293908aab5b)]
    #[bench::alternating(args = (10usize), setup = setup_native_29ab9293908aab5b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_29ab9293908aab5b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_29ab9293908aab5b)]
    fn native_29ab9293908aab5b(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_29ab9293908aab5b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_29ab9293908aab5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_29AB9293908AAB5B,
        GROUP_NAME,
        "count_rust_mandriva_linux_d_m_29ab9293908aab5b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_29ab9293908aab5b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_29ab9293908aab5b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_29ab9293908aab5b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_29ab9293908aab5b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_29ab9293908aab5b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_29ab9293908aab5b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_29ab9293908aab5b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_29ab9293908aab5b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_29ab9293908aab5b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_29ab9293908aab5b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_29ab9293908aab5b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_29ab9293908aab5b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_29ab9293908aab5b)]
    fn rust_29ab9293908aab5b(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_29ab9293908aab5b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_29ab9293908aab5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_29AB9293908AAB5B,
        GROUP_NAME,
        "count_rust_mandriva_linux_d_m_29ab9293908aab5b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_29ab9293908aab5b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_29ab9293908aab5b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_29ab9293908aab5b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_29ab9293908aab5b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_29ab9293908aab5b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_29ab9293908aab5b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_29ab9293908aab5b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_29ab9293908aab5b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_29ab9293908aab5b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_29ab9293908aab5b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_29ab9293908aab5b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_29ab9293908aab5b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_29ab9293908aab5b)]
    fn reference_29ab9293908aab5b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_29ab9293908aab5b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_87ee0088f4f90d8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_87EE0088F4F90D8D,
        GROUP_NAME,
        "count_rust_sony_bdp_87ee0088f4f90d8d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_87ee0088f4f90d8d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_87ee0088f4f90d8d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_87ee0088f4f90d8d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_87ee0088f4f90d8d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_87ee0088f4f90d8d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_87ee0088f4f90d8d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_87ee0088f4f90d8d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_87ee0088f4f90d8d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_87ee0088f4f90d8d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_87ee0088f4f90d8d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_87ee0088f4f90d8d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_87ee0088f4f90d8d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_87ee0088f4f90d8d)]
    fn rust_87ee0088f4f90d8d(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_87ee0088f4f90d8d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_87ee0088f4f90d8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_87EE0088F4F90D8D,
        GROUP_NAME,
        "count_rust_sony_bdp_87ee0088f4f90d8d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_87ee0088f4f90d8d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_87ee0088f4f90d8d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_87ee0088f4f90d8d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_87ee0088f4f90d8d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_87ee0088f4f90d8d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_87ee0088f4f90d8d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_87ee0088f4f90d8d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_87ee0088f4f90d8d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_87ee0088f4f90d8d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_87ee0088f4f90d8d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_87ee0088f4f90d8d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_87ee0088f4f90d8d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_87ee0088f4f90d8d)]
    fn reference_87ee0088f4f90d8d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_87ee0088f4f90d8d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_df27b586c530e2cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DF27B586C530E2CF,
        GROUP_NAME,
        "count_pcre_cpu_os_iphone_os_df27b586c530e2cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_df27b586c530e2cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_df27b586c530e2cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_df27b586c530e2cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_df27b586c530e2cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_df27b586c530e2cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_df27b586c530e2cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_df27b586c530e2cf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_df27b586c530e2cf)]
    #[bench::space_run(args = (8usize), setup = setup_native_df27b586c530e2cf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_df27b586c530e2cf)]
    #[bench::alternating(args = (10usize), setup = setup_native_df27b586c530e2cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_df27b586c530e2cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_df27b586c530e2cf)]
    fn native_df27b586c530e2cf(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_df27b586c530e2cf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_df27b586c530e2cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DF27B586C530E2CF,
        GROUP_NAME,
        "count_rust_cpu_os_iphone_os_df27b586c530e2cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_df27b586c530e2cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_df27b586c530e2cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_df27b586c530e2cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_df27b586c530e2cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_df27b586c530e2cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_df27b586c530e2cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_df27b586c530e2cf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_df27b586c530e2cf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_df27b586c530e2cf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_df27b586c530e2cf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_df27b586c530e2cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_df27b586c530e2cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_df27b586c530e2cf)]
    fn rust_df27b586c530e2cf(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_df27b586c530e2cf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_df27b586c530e2cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DF27B586C530E2CF,
        GROUP_NAME,
        "count_rust_cpu_os_iphone_os_df27b586c530e2cf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_df27b586c530e2cf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_df27b586c530e2cf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_df27b586c530e2cf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_df27b586c530e2cf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_df27b586c530e2cf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_df27b586c530e2cf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_df27b586c530e2cf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_df27b586c530e2cf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_df27b586c530e2cf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_df27b586c530e2cf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_df27b586c530e2cf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_df27b586c530e2cf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_df27b586c530e2cf)]
    fn reference_df27b586c530e2cf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_df27b586c530e2cf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ff90460924570554(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FF90460924570554,
        GROUP_NAME,
        "count_pcre_cpu_os_iphone_os_ff90460924570554"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ff90460924570554)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ff90460924570554)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ff90460924570554)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ff90460924570554)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ff90460924570554)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ff90460924570554)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ff90460924570554)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ff90460924570554)]
    #[bench::space_run(args = (8usize), setup = setup_native_ff90460924570554)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ff90460924570554)]
    #[bench::alternating(args = (10usize), setup = setup_native_ff90460924570554)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ff90460924570554)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ff90460924570554)]
    fn native_ff90460924570554(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ff90460924570554"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ff90460924570554(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FF90460924570554,
        GROUP_NAME,
        "count_rust_cpu_os_iphone_os_ff90460924570554"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ff90460924570554)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ff90460924570554)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ff90460924570554)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ff90460924570554)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ff90460924570554)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ff90460924570554)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ff90460924570554)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ff90460924570554)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ff90460924570554)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ff90460924570554)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ff90460924570554)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ff90460924570554)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ff90460924570554)]
    fn rust_ff90460924570554(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ff90460924570554"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ff90460924570554(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FF90460924570554,
        GROUP_NAME,
        "count_rust_cpu_os_iphone_os_ff90460924570554"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ff90460924570554)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ff90460924570554)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ff90460924570554)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ff90460924570554)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ff90460924570554)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ff90460924570554)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ff90460924570554)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ff90460924570554)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ff90460924570554)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ff90460924570554)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ff90460924570554)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ff90460924570554)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ff90460924570554)]
    fn reference_ff90460924570554(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ff90460924570554"
        );
        std::hint::black_box(result)
    }
    fn setup_native_995f485d7ff75bf6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_995F485D7FF75BF6,
        GROUP_NAME,
        "count_pcre_black_bb_erry_bb10_995f485d7ff75bf6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_995f485d7ff75bf6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_995f485d7ff75bf6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_995f485d7ff75bf6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_995f485d7ff75bf6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_995f485d7ff75bf6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_995f485d7ff75bf6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_995f485d7ff75bf6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_995f485d7ff75bf6)]
    #[bench::space_run(args = (8usize), setup = setup_native_995f485d7ff75bf6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_995f485d7ff75bf6)]
    #[bench::alternating(args = (10usize), setup = setup_native_995f485d7ff75bf6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_995f485d7ff75bf6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_995f485d7ff75bf6)]
    fn native_995f485d7ff75bf6(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_995f485d7ff75bf6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_995f485d7ff75bf6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_995F485D7FF75BF6,
        GROUP_NAME,
        "count_rust_black_bb_erry_bb10_995f485d7ff75bf6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_995f485d7ff75bf6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_995f485d7ff75bf6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_995f485d7ff75bf6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_995f485d7ff75bf6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_995f485d7ff75bf6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_995f485d7ff75bf6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_995f485d7ff75bf6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_995f485d7ff75bf6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_995f485d7ff75bf6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_995f485d7ff75bf6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_995f485d7ff75bf6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_995f485d7ff75bf6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_995f485d7ff75bf6)]
    fn rust_995f485d7ff75bf6(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_995f485d7ff75bf6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_995f485d7ff75bf6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_995F485D7FF75BF6,
        GROUP_NAME,
        "count_rust_black_bb_erry_bb10_995f485d7ff75bf6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_995f485d7ff75bf6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_995f485d7ff75bf6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_995f485d7ff75bf6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_995f485d7ff75bf6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_995f485d7ff75bf6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_995f485d7ff75bf6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_995f485d7ff75bf6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_995f485d7ff75bf6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_995f485d7ff75bf6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_995f485d7ff75bf6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_995f485d7ff75bf6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_995f485d7ff75bf6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_995f485d7ff75bf6)]
    fn reference_995f485d7ff75bf6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_995f485d7ff75bf6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c12cc2a1e68b6b7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C12CC2A1E68B6B7E,
        GROUP_NAME,
        "count_pcre_uc_browser_ucweb_ucmobile_c12cc2a1e68b6b7e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c12cc2a1e68b6b7e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c12cc2a1e68b6b7e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c12cc2a1e68b6b7e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c12cc2a1e68b6b7e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c12cc2a1e68b6b7e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c12cc2a1e68b6b7e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c12cc2a1e68b6b7e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c12cc2a1e68b6b7e)]
    #[bench::space_run(args = (8usize), setup = setup_native_c12cc2a1e68b6b7e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c12cc2a1e68b6b7e)]
    #[bench::alternating(args = (10usize), setup = setup_native_c12cc2a1e68b6b7e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c12cc2a1e68b6b7e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c12cc2a1e68b6b7e)]
    fn native_c12cc2a1e68b6b7e(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c12cc2a1e68b6b7e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c12cc2a1e68b6b7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C12CC2A1E68B6B7E,
        GROUP_NAME,
        "count_rust_uc_browser_ucweb_ucmobile_c12cc2a1e68b6b7e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c12cc2a1e68b6b7e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c12cc2a1e68b6b7e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c12cc2a1e68b6b7e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c12cc2a1e68b6b7e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c12cc2a1e68b6b7e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c12cc2a1e68b6b7e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c12cc2a1e68b6b7e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c12cc2a1e68b6b7e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c12cc2a1e68b6b7e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c12cc2a1e68b6b7e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c12cc2a1e68b6b7e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c12cc2a1e68b6b7e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c12cc2a1e68b6b7e)]
    fn rust_c12cc2a1e68b6b7e(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c12cc2a1e68b6b7e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c12cc2a1e68b6b7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C12CC2A1E68B6B7E,
        GROUP_NAME,
        "count_rust_uc_browser_ucweb_ucmobile_c12cc2a1e68b6b7e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c12cc2a1e68b6b7e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c12cc2a1e68b6b7e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c12cc2a1e68b6b7e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c12cc2a1e68b6b7e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c12cc2a1e68b6b7e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c12cc2a1e68b6b7e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c12cc2a1e68b6b7e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c12cc2a1e68b6b7e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c12cc2a1e68b6b7e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c12cc2a1e68b6b7e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c12cc2a1e68b6b7e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c12cc2a1e68b6b7e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c12cc2a1e68b6b7e)]
    fn reference_c12cc2a1e68b6b7e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c12cc2a1e68b6b7e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bbc601c453eb28c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BBC601C453EB28C8,
        GROUP_NAME,
        "count_pcre_twitter_for_iphone_ipad_bbc601c453eb28c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bbc601c453eb28c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bbc601c453eb28c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bbc601c453eb28c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bbc601c453eb28c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bbc601c453eb28c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bbc601c453eb28c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bbc601c453eb28c8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bbc601c453eb28c8)]
    #[bench::space_run(args = (8usize), setup = setup_native_bbc601c453eb28c8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bbc601c453eb28c8)]
    #[bench::alternating(args = (10usize), setup = setup_native_bbc601c453eb28c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bbc601c453eb28c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bbc601c453eb28c8)]
    fn native_bbc601c453eb28c8(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bbc601c453eb28c8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bbc601c453eb28c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BBC601C453EB28C8,
        GROUP_NAME,
        "count_rust_twitter_for_iphone_ipad_bbc601c453eb28c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bbc601c453eb28c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bbc601c453eb28c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bbc601c453eb28c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bbc601c453eb28c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bbc601c453eb28c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bbc601c453eb28c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bbc601c453eb28c8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bbc601c453eb28c8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bbc601c453eb28c8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bbc601c453eb28c8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bbc601c453eb28c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bbc601c453eb28c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bbc601c453eb28c8)]
    fn rust_bbc601c453eb28c8(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bbc601c453eb28c8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bbc601c453eb28c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BBC601C453EB28C8,
        GROUP_NAME,
        "count_rust_twitter_for_iphone_ipad_bbc601c453eb28c8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bbc601c453eb28c8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bbc601c453eb28c8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bbc601c453eb28c8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bbc601c453eb28c8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bbc601c453eb28c8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bbc601c453eb28c8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bbc601c453eb28c8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bbc601c453eb28c8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bbc601c453eb28c8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bbc601c453eb28c8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bbc601c453eb28c8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bbc601c453eb28c8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bbc601c453eb28c8)]
    fn reference_bbc601c453eb28c8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bbc601c453eb28c8"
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
                criterion::BenchmarkId::new(NATIVE_55DE3BE146829E11.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_55de3be146829e11(regime);
                    bencher.iter(|| native_55de3be146829e11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_55DE3BE146829E11.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_55de3be146829e11(regime);
                    bencher.iter(|| rust_55de3be146829e11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_55DE3BE146829E11.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_55de3be146829e11(regime);
                    bencher.iter(|| reference_55de3be146829e11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6FA5A6FF56A1172E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6fa5a6ff56a1172e(regime);
                    bencher.iter(|| native_6fa5a6ff56a1172e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6FA5A6FF56A1172E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6fa5a6ff56a1172e(regime);
                    bencher.iter(|| rust_6fa5a6ff56a1172e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6FA5A6FF56A1172E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6fa5a6ff56a1172e(regime);
                    bencher.iter(|| reference_6fa5a6ff56a1172e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8559DCEAC6679B71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8559dceac6679b71(regime);
                    bencher.iter(|| native_8559dceac6679b71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8559DCEAC6679B71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8559dceac6679b71(regime);
                    bencher.iter(|| rust_8559dceac6679b71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8559DCEAC6679B71.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8559dceac6679b71(regime);
                    bencher.iter(|| reference_8559dceac6679b71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C873FE5324B82EAA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c873fe5324b82eaa(regime);
                    bencher.iter(|| native_c873fe5324b82eaa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C873FE5324B82EAA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c873fe5324b82eaa(regime);
                    bencher.iter(|| rust_c873fe5324b82eaa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C873FE5324B82EAA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c873fe5324b82eaa(regime);
                    bencher.iter(|| reference_c873fe5324b82eaa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EE1ABDAD1D6DFCD7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ee1abdad1d6dfcd7(regime);
                    bencher.iter(|| native_ee1abdad1d6dfcd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EE1ABDAD1D6DFCD7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ee1abdad1d6dfcd7(regime);
                    bencher.iter(|| rust_ee1abdad1d6dfcd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EE1ABDAD1D6DFCD7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ee1abdad1d6dfcd7(regime);
                    bencher.iter(|| reference_ee1abdad1d6dfcd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_10E96F138DC43D6B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_10e96f138dc43d6b(regime);
                    bencher.iter(|| native_10e96f138dc43d6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_10E96F138DC43D6B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_10e96f138dc43d6b(regime);
                    bencher.iter(|| rust_10e96f138dc43d6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_10E96F138DC43D6B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_10e96f138dc43d6b(regime);
                    bencher.iter(|| reference_10e96f138dc43d6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1893400EBEE9CD0B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1893400ebee9cd0b(regime);
                    bencher.iter(|| native_1893400ebee9cd0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1893400EBEE9CD0B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1893400ebee9cd0b(regime);
                    bencher.iter(|| rust_1893400ebee9cd0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1893400EBEE9CD0B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1893400ebee9cd0b(regime);
                    bencher.iter(|| reference_1893400ebee9cd0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AA96B7B1FF4CFD14.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aa96b7b1ff4cfd14(regime);
                    bencher.iter(|| native_aa96b7b1ff4cfd14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AA96B7B1FF4CFD14.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aa96b7b1ff4cfd14(regime);
                    bencher.iter(|| rust_aa96b7b1ff4cfd14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AA96B7B1FF4CFD14.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aa96b7b1ff4cfd14(regime);
                    bencher.iter(|| reference_aa96b7b1ff4cfd14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_27B4F58465CDACDA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_27b4f58465cdacda(regime);
                    bencher.iter(|| rust_27b4f58465cdacda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_27B4F58465CDACDA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_27b4f58465cdacda(regime);
                    bencher.iter(|| reference_27b4f58465cdacda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C6185BFF9CD137B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c6185bff9cd137b6(regime);
                    bencher.iter(|| native_c6185bff9cd137b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C6185BFF9CD137B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c6185bff9cd137b6(regime);
                    bencher.iter(|| rust_c6185bff9cd137b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C6185BFF9CD137B6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c6185bff9cd137b6(regime);
                    bencher.iter(|| reference_c6185bff9cd137b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9B7358E855461546.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9b7358e855461546(regime);
                    bencher.iter(|| native_9b7358e855461546(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9B7358E855461546.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9b7358e855461546(regime);
                    bencher.iter(|| rust_9b7358e855461546(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9B7358E855461546.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9b7358e855461546(regime);
                    bencher.iter(|| reference_9b7358e855461546(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1BC284A5BF0C5B01.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1bc284a5bf0c5b01(regime);
                    bencher.iter(|| native_1bc284a5bf0c5b01(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1BC284A5BF0C5B01.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1bc284a5bf0c5b01(regime);
                    bencher.iter(|| rust_1bc284a5bf0c5b01(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1BC284A5BF0C5B01.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1bc284a5bf0c5b01(regime);
                    bencher.iter(|| reference_1bc284a5bf0c5b01(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E150E225F980053C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e150e225f980053c(regime);
                    bencher.iter(|| native_e150e225f980053c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E150E225F980053C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e150e225f980053c(regime);
                    bencher.iter(|| rust_e150e225f980053c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E150E225F980053C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e150e225f980053c(regime);
                    bencher.iter(|| reference_e150e225f980053c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_54B3F56D8A5A0239.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_54b3f56d8a5a0239(regime);
                    bencher.iter(|| native_54b3f56d8a5a0239(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_54B3F56D8A5A0239.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_54b3f56d8a5a0239(regime);
                    bencher.iter(|| rust_54b3f56d8a5a0239(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_54B3F56D8A5A0239.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_54b3f56d8a5a0239(regime);
                    bencher.iter(|| reference_54b3f56d8a5a0239(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_43CD100CFF1C2177.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_43cd100cff1c2177(regime);
                    bencher.iter(|| native_43cd100cff1c2177(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_43CD100CFF1C2177.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_43cd100cff1c2177(regime);
                    bencher.iter(|| rust_43cd100cff1c2177(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_43CD100CFF1C2177.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_43cd100cff1c2177(regime);
                    bencher.iter(|| reference_43cd100cff1c2177(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5AE9AED6C8D08BF5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5ae9aed6c8d08bf5(regime);
                    bencher.iter(|| native_5ae9aed6c8d08bf5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5AE9AED6C8D08BF5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5ae9aed6c8d08bf5(regime);
                    bencher.iter(|| rust_5ae9aed6c8d08bf5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5AE9AED6C8D08BF5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5ae9aed6c8d08bf5(regime);
                    bencher.iter(|| reference_5ae9aed6c8d08bf5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9696CEFB0594DB34.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9696cefb0594db34(regime);
                    bencher.iter(|| native_9696cefb0594db34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9696CEFB0594DB34.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9696cefb0594db34(regime);
                    bencher.iter(|| rust_9696cefb0594db34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9696CEFB0594DB34.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9696cefb0594db34(regime);
                    bencher.iter(|| reference_9696cefb0594db34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CC0F5325BD04D93A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cc0f5325bd04d93a(regime);
                    bencher.iter(|| native_cc0f5325bd04d93a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC0F5325BD04D93A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc0f5325bd04d93a(regime);
                    bencher.iter(|| rust_cc0f5325bd04d93a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC0F5325BD04D93A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc0f5325bd04d93a(regime);
                    bencher.iter(|| reference_cc0f5325bd04d93a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E0E5313CD0F29C4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e0e5313cd0f29c4f(regime);
                    bencher.iter(|| native_e0e5313cd0f29c4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E0E5313CD0F29C4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e0e5313cd0f29c4f(regime);
                    bencher.iter(|| rust_e0e5313cd0f29c4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E0E5313CD0F29C4F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e0e5313cd0f29c4f(regime);
                    bencher.iter(|| reference_e0e5313cd0f29c4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D41A8249E8F8A28E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d41a8249e8f8a28e(regime);
                    bencher.iter(|| native_d41a8249e8f8a28e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D41A8249E8F8A28E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d41a8249e8f8a28e(regime);
                    bencher.iter(|| rust_d41a8249e8f8a28e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D41A8249E8F8A28E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d41a8249e8f8a28e(regime);
                    bencher.iter(|| reference_d41a8249e8f8a28e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_432C8933CE98B4F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_432c8933ce98b4f8(regime);
                    bencher.iter(|| native_432c8933ce98b4f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_432C8933CE98B4F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_432c8933ce98b4f8(regime);
                    bencher.iter(|| rust_432c8933ce98b4f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_432C8933CE98B4F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_432c8933ce98b4f8(regime);
                    bencher.iter(|| reference_432c8933ce98b4f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D70AAC37CAD48F8F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d70aac37cad48f8f(regime);
                    bencher.iter(|| native_d70aac37cad48f8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D70AAC37CAD48F8F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d70aac37cad48f8f(regime);
                    bencher.iter(|| rust_d70aac37cad48f8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D70AAC37CAD48F8F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d70aac37cad48f8f(regime);
                    bencher.iter(|| reference_d70aac37cad48f8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B67DF4CCA4D8BD2F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b67df4cca4d8bd2f(regime);
                    bencher.iter(|| native_b67df4cca4d8bd2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B67DF4CCA4D8BD2F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b67df4cca4d8bd2f(regime);
                    bencher.iter(|| rust_b67df4cca4d8bd2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B67DF4CCA4D8BD2F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b67df4cca4d8bd2f(regime);
                    bencher.iter(|| reference_b67df4cca4d8bd2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D8932BD13AD030E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d8932bd13ad030e2(regime);
                    bencher.iter(|| native_d8932bd13ad030e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D8932BD13AD030E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d8932bd13ad030e2(regime);
                    bencher.iter(|| rust_d8932bd13ad030e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D8932BD13AD030E2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d8932bd13ad030e2(regime);
                    bencher.iter(|| reference_d8932bd13ad030e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_11223720027ADAE0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_11223720027adae0(regime);
                    bencher.iter(|| native_11223720027adae0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_11223720027ADAE0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_11223720027adae0(regime);
                    bencher.iter(|| rust_11223720027adae0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_11223720027ADAE0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_11223720027adae0(regime);
                    bencher.iter(|| reference_11223720027adae0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_29AB9293908AAB5B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_29ab9293908aab5b(regime);
                    bencher.iter(|| native_29ab9293908aab5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_29AB9293908AAB5B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_29ab9293908aab5b(regime);
                    bencher.iter(|| rust_29ab9293908aab5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_29AB9293908AAB5B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_29ab9293908aab5b(regime);
                    bencher.iter(|| reference_29ab9293908aab5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_87EE0088F4F90D8D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_87ee0088f4f90d8d(regime);
                    bencher.iter(|| rust_87ee0088f4f90d8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_87EE0088F4F90D8D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_87ee0088f4f90d8d(regime);
                    bencher.iter(|| reference_87ee0088f4f90d8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DF27B586C530E2CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_df27b586c530e2cf(regime);
                    bencher.iter(|| native_df27b586c530e2cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DF27B586C530E2CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_df27b586c530e2cf(regime);
                    bencher.iter(|| rust_df27b586c530e2cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DF27B586C530E2CF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_df27b586c530e2cf(regime);
                    bencher.iter(|| reference_df27b586c530e2cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FF90460924570554.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ff90460924570554(regime);
                    bencher.iter(|| native_ff90460924570554(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FF90460924570554.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ff90460924570554(regime);
                    bencher.iter(|| rust_ff90460924570554(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FF90460924570554.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ff90460924570554(regime);
                    bencher.iter(|| reference_ff90460924570554(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_995F485D7FF75BF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_995f485d7ff75bf6(regime);
                    bencher.iter(|| native_995f485d7ff75bf6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_995F485D7FF75BF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_995f485d7ff75bf6(regime);
                    bencher.iter(|| rust_995f485d7ff75bf6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_995F485D7FF75BF6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_995f485d7ff75bf6(regime);
                    bencher.iter(|| reference_995f485d7ff75bf6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C12CC2A1E68B6B7E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c12cc2a1e68b6b7e(regime);
                    bencher.iter(|| native_c12cc2a1e68b6b7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C12CC2A1E68B6B7E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c12cc2a1e68b6b7e(regime);
                    bencher.iter(|| rust_c12cc2a1e68b6b7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C12CC2A1E68B6B7E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c12cc2a1e68b6b7e(regime);
                    bencher.iter(|| reference_c12cc2a1e68b6b7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BBC601C453EB28C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bbc601c453eb28c8(regime);
                    bencher.iter(|| native_bbc601c453eb28c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BBC601C453EB28C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bbc601c453eb28c8(regime);
                    bencher.iter(|| rust_bbc601c453eb28c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BBC601C453EB28C8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bbc601c453eb28c8(regime);
                    bencher.iter(|| reference_bbc601c453eb28c8(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_55DE3BE146829E11 , RUST_55DE3BE146829E11 , REFERENCE_55DE3BE146829E11 , NATIVE_6FA5A6FF56A1172E , RUST_6FA5A6FF56A1172E , REFERENCE_6FA5A6FF56A1172E , NATIVE_8559DCEAC6679B71 , RUST_8559DCEAC6679B71 , REFERENCE_8559DCEAC6679B71 , NATIVE_C873FE5324B82EAA , RUST_C873FE5324B82EAA , REFERENCE_C873FE5324B82EAA , NATIVE_EE1ABDAD1D6DFCD7 , RUST_EE1ABDAD1D6DFCD7 , REFERENCE_EE1ABDAD1D6DFCD7 , NATIVE_10E96F138DC43D6B , RUST_10E96F138DC43D6B , REFERENCE_10E96F138DC43D6B , NATIVE_1893400EBEE9CD0B , RUST_1893400EBEE9CD0B , REFERENCE_1893400EBEE9CD0B , NATIVE_AA96B7B1FF4CFD14 , RUST_AA96B7B1FF4CFD14 , REFERENCE_AA96B7B1FF4CFD14 , RUST_27B4F58465CDACDA , REFERENCE_27B4F58465CDACDA , NATIVE_C6185BFF9CD137B6 , RUST_C6185BFF9CD137B6 , REFERENCE_C6185BFF9CD137B6 , NATIVE_9B7358E855461546 , RUST_9B7358E855461546 , REFERENCE_9B7358E855461546 , NATIVE_1BC284A5BF0C5B01 , RUST_1BC284A5BF0C5B01 , REFERENCE_1BC284A5BF0C5B01 , NATIVE_E150E225F980053C , RUST_E150E225F980053C , REFERENCE_E150E225F980053C , NATIVE_54B3F56D8A5A0239 , RUST_54B3F56D8A5A0239 , REFERENCE_54B3F56D8A5A0239 , NATIVE_43CD100CFF1C2177 , RUST_43CD100CFF1C2177 , REFERENCE_43CD100CFF1C2177 , NATIVE_5AE9AED6C8D08BF5 , RUST_5AE9AED6C8D08BF5 , REFERENCE_5AE9AED6C8D08BF5 , NATIVE_9696CEFB0594DB34 , RUST_9696CEFB0594DB34 , REFERENCE_9696CEFB0594DB34 , NATIVE_CC0F5325BD04D93A , RUST_CC0F5325BD04D93A , REFERENCE_CC0F5325BD04D93A , NATIVE_E0E5313CD0F29C4F , RUST_E0E5313CD0F29C4F , REFERENCE_E0E5313CD0F29C4F , NATIVE_D41A8249E8F8A28E , RUST_D41A8249E8F8A28E , REFERENCE_D41A8249E8F8A28E , NATIVE_432C8933CE98B4F8 , RUST_432C8933CE98B4F8 , REFERENCE_432C8933CE98B4F8 , NATIVE_D70AAC37CAD48F8F , RUST_D70AAC37CAD48F8F , REFERENCE_D70AAC37CAD48F8F , NATIVE_B67DF4CCA4D8BD2F , RUST_B67DF4CCA4D8BD2F , REFERENCE_B67DF4CCA4D8BD2F , NATIVE_D8932BD13AD030E2 , RUST_D8932BD13AD030E2 , REFERENCE_D8932BD13AD030E2 , NATIVE_11223720027ADAE0 , RUST_11223720027ADAE0 , REFERENCE_11223720027ADAE0 , NATIVE_29AB9293908AAB5B , RUST_29AB9293908AAB5B , REFERENCE_29AB9293908AAB5B , RUST_87EE0088F4F90D8D , REFERENCE_87EE0088F4F90D8D , NATIVE_DF27B586C530E2CF , RUST_DF27B586C530E2CF , REFERENCE_DF27B586C530E2CF , NATIVE_FF90460924570554 , RUST_FF90460924570554 , REFERENCE_FF90460924570554 , NATIVE_995F485D7FF75BF6 , RUST_995F485D7FF75BF6 , REFERENCE_995F485D7FF75BF6 , NATIVE_C12CC2A1E68B6B7E , RUST_C12CC2A1E68B6B7E , REFERENCE_C12CC2A1E68B6B7E , NATIVE_BBC601C453EB28C8 , RUST_BBC601C453EB28C8 , REFERENCE_BBC601C453EB28C8] , } , } ,);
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
