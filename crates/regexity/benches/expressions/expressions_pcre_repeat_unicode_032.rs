//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_032";
regexity::regex!(
    Native0,
    "CFNetwork/6.{0,100} Darwin/(14)\\.\\d+",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "CFNetwork/6.{0,100} Darwin/(14)\\.\\d+",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "CFNetwork/.{0,100} Darwin/(13)\\.\\d+",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "CFNetwork/.{0,100} Darwin/(13)\\.\\d+",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "CFNetwork/8.{0,100} Darwin/(16)\\.\\d+",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "CFNetwork/8.{0,100} Darwin/(16)\\.\\d+",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "CFNetwork/.{0,100} Darwin/(10)\\.\\d+",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "CFNetwork/.{0,100} Darwin/(10)\\.\\d+",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "CFNetwork/.{0,100} Darwin/(23)\\.\\d+",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "CFNetwork/.{0,100} Darwin/(23)\\.\\d+",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "CFNetwork/.{0,100} Darwin/(24)\\.\\d+",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "CFNetwork/.{0,100} Darwin/(24)\\.\\d+",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "CFNetwork/8.{0,100} Darwin/(17)\\.\\d+",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "CFNetwork/8.{0,100} Darwin/(17)\\.\\d+",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "CFNetwork/.{0,100} Darwin/(11)\\.\\d+",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "CFNetwork/.{0,100} Darwin/(11)\\.\\d+",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\[FB.{0,300};", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\[FB.{0,300};", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "CFNetwork/.{0,100} Darwin/", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "CFNetwork/.{0,100} Darwin/", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "4D,.{0,6}5A", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "4D,.{0,6}5A", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "50,.{0,6}45", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "50,.{0,6}45", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "Title.?\\(who cis\\)", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "Title.?\\(who cis\\)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "Creator.?\\(yen vaw\\)", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "Creator.?\\(yen vaw\\)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "Author.?\\(ser pes\\)", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "Author.?\\(ser pes\\)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "_GET\\s?\\[", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "_GET\\s?\\[", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "module\\s?version", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "module\\s?version", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\n\\s{0,2}\\*{1}", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\n\\s{0,2}\\*{1}", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "_POST\\s?\\[", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "_POST\\s?\\[", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, ":\\s{0,20}eval}", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, ":\\s{0,20}eval}", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "Google.{0,50}/\\+/web/snippet", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "Google.{0,50}/\\+/web/snippet", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "_REQUEST\\s?\\[", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "_REQUEST\\s?\\[", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "CFNetwork/8.{0,100} Darwin/17\\.2\\.\\d+",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "CFNetwork/8.{0,100} Darwin/17\\.2\\.\\d+",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "CFNetwork/13.{0,100} Darwin/21\\.1\\.\\d+",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "CFNetwork/13.{0,100} Darwin/21\\.1\\.\\d+",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "CFNetwork/8.{0,100} Darwin/17\\.5\\.\\d+",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "CFNetwork/8.{0,100} Darwin/17\\.5\\.\\d+",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "CFNetwork/8.{0,100} Darwin/16\\.6\\.\\d+",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "CFNetwork/8.{0,100} Darwin/16\\.6\\.\\d+",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "CFNetwork/13.{0,100} Darwin/21\\.6\\.\\d+",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "CFNetwork/13.{0,100} Darwin/21\\.6\\.\\d+",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "CFNetwork/13.{0,100} Darwin/21\\.4\\.\\d+",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "CFNetwork/13.{0,100} Darwin/21\\.4\\.\\d+",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "CFNetwork/7.{0,100} Darwin/15\\.6\\.\\d+",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "CFNetwork/7.{0,100} Darwin/15\\.6\\.\\d+",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "CFNetwork/11.{0,100} Darwin/19\\.6\\.\\d+",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "CFNetwork/11.{0,100} Darwin/19\\.6\\.\\d+",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "CFNetwork/8.{0,100} Darwin/16\\.7\\.\\d+",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "CFNetwork/8.{0,100} Darwin/16\\.7\\.\\d+",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "CFNetwork/12.{0,100} Darwin/20\\.3\\.\\d+",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "CFNetwork/12.{0,100} Darwin/20\\.3\\.\\d+",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 4711usize,
        id: "973c4d5050109c11",
        pattern: "CFNetwork/6.{0,100} Darwin/(14)\\.\\d+",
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
        index: 4677usize,
        id: "9c731c8377de76e4",
        pattern: "CFNetwork/.{0,100} Darwin/(13)\\.\\d+",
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
        index: 4717usize,
        id: "b115901a23a53941",
        pattern: "CFNetwork/8.{0,100} Darwin/(16)\\.\\d+",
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
        index: 4675usize,
        id: "c447fb8379396d01",
        pattern: "CFNetwork/.{0,100} Darwin/(10)\\.\\d+",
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
        index: 4681usize,
        id: "caab884e2c961567",
        pattern: "CFNetwork/.{0,100} Darwin/(23)\\.\\d+",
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
        index: 4682usize,
        id: "d10150039ee5a392",
        pattern: "CFNetwork/.{0,100} Darwin/(24)\\.\\d+",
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
        index: 4718usize,
        id: "ec64e9a6388419be",
        pattern: "CFNetwork/8.{0,100} Darwin/(17)\\.\\d+",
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
        index: 4676usize,
        id: "fa2f2a9726ac957e",
        pattern: "CFNetwork/.{0,100} Darwin/(11)\\.\\d+",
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
        index: 7383usize,
        id: "026abdbc0bc18df0",
        pattern: "\\[FB.{0,300};",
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
        index: 4674usize,
        id: "100f1a2e563c5f4e",
        pattern: "CFNetwork/.{0,100} Darwin/",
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
        index: 3703usize,
        id: "2e6de4d3a32be1e3",
        pattern: "4D,.{0,6}5A",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/utils/suspicious_strings.yar",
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
        index: 3705usize,
        id: "329a6fc5ecf2ba09",
        pattern: "50,.{0,6}45",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/utils/suspicious_strings.yar",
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
        index: 5198usize,
        id: "36ae9df5e05f3448",
        pattern: "Title.?\\(who cis\\)",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_PDF.yar",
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
        index: 4790usize,
        id: "797936b497289f6d",
        pattern: "Creator.?\\(yen vaw\\)",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_PDF.yar",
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
        index: 4647usize,
        id: "8f45272f3258965e",
        pattern: "Author.?\\(ser pes\\)",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_PDF.yar",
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
        index: 12989usize,
        id: "9edddec81c9ec309",
        pattern: "_GET\\s?\\[",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 13560usize,
        id: "ad5e42817490717f",
        pattern: "module\\s?version",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/MALW_TRITON_ICS_FRAMEWORK.yar",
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
        index: 8099usize,
        id: "bbf8359e1af99e7f",
        pattern: "\\n\\s{0,2}\\*{1}",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/Rakefile",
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
        index: 12990usize,
        id: "cda9caae58d983d7",
        pattern: "_POST\\s?\\[",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 3733usize,
        id: "e8e77e4c3e0cf307",
        pattern: ":\\s{0,20}eval}",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 4867usize,
        id: "eda808f0b93e99ce",
        pattern: "Google.{0,50}/\\+/web/snippet",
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
        index: 12991usize,
        id: "f7fe426491494d66",
        pattern: "_REQUEST\\s?\\[",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 4724usize,
        id: "072793972b811efb",
        pattern: "CFNetwork/8.{0,100} Darwin/17\\.2\\.\\d+",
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
        index: 4704usize,
        id: "0ed2658ee3177d2f",
        pattern: "CFNetwork/13.{0,100} Darwin/21\\.1\\.\\d+",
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
        index: 4727usize,
        id: "1ca0ab1e16396cd0",
        pattern: "CFNetwork/8.{0,100} Darwin/17\\.5\\.\\d+",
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
        index: 4721usize,
        id: "1ed71db1d16bf864",
        pattern: "CFNetwork/8.{0,100} Darwin/16\\.6\\.\\d+",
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
        index: 4709usize,
        id: "2f4e530a0385c1dc",
        pattern: "CFNetwork/13.{0,100} Darwin/21\\.6\\.\\d+",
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
        index: 4707usize,
        id: "38b8e493abc5286a",
        pattern: "CFNetwork/13.{0,100} Darwin/21\\.4\\.\\d+",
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
        index: 4716usize,
        id: "3e95c2a62f9c1fac",
        pattern: "CFNetwork/7.{0,100} Darwin/15\\.6\\.\\d+",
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
        index: 4696usize,
        id: "3f882e1acd8bb435",
        pattern: "CFNetwork/11.{0,100} Darwin/19\\.6\\.\\d+",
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
        index: 4722usize,
        id: "41fb435ead0a3125",
        pattern: "CFNetwork/8.{0,100} Darwin/16\\.7\\.\\d+",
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
        index: 4699usize,
        id: "44b03c57dc77e81d",
        pattern: "CFNetwork/12.{0,100} Darwin/20\\.3\\.\\d+",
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
    fn setup_rust_973c4d5050109c11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_973C4D5050109C11,
        GROUP_NAME,
        "count_rust_cfnetwork_6_0_100_973c4d5050109c11"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_973c4d5050109c11)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_973c4d5050109c11)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_973c4d5050109c11)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_973c4d5050109c11)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_973c4d5050109c11)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_973c4d5050109c11)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_973c4d5050109c11)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_973c4d5050109c11)]
    #[bench::space_run(args = (8usize), setup = setup_rust_973c4d5050109c11)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_973c4d5050109c11)]
    #[bench::alternating(args = (10usize), setup = setup_rust_973c4d5050109c11)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_973c4d5050109c11)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_973c4d5050109c11)]
    fn rust_973c4d5050109c11(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_973c4d5050109c11"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_973c4d5050109c11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_973C4D5050109C11,
        GROUP_NAME,
        "count_rust_cfnetwork_6_0_100_973c4d5050109c11"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_973c4d5050109c11)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_973c4d5050109c11)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_973c4d5050109c11)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_973c4d5050109c11)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_973c4d5050109c11)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_973c4d5050109c11)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_973c4d5050109c11)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_973c4d5050109c11)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_973c4d5050109c11)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_973c4d5050109c11)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_973c4d5050109c11)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_973c4d5050109c11)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_973c4d5050109c11)]
    fn reference_973c4d5050109c11(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_973c4d5050109c11"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9c731c8377de76e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9C731C8377DE76E4,
        GROUP_NAME,
        "count_rust_cfnetwork_0_100_darwin_9c731c8377de76e4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9c731c8377de76e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9c731c8377de76e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9c731c8377de76e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9c731c8377de76e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9c731c8377de76e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9c731c8377de76e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9c731c8377de76e4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9c731c8377de76e4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9c731c8377de76e4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9c731c8377de76e4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9c731c8377de76e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9c731c8377de76e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9c731c8377de76e4)]
    fn rust_9c731c8377de76e4(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9c731c8377de76e4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9c731c8377de76e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9C731C8377DE76E4,
        GROUP_NAME,
        "count_rust_cfnetwork_0_100_darwin_9c731c8377de76e4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9c731c8377de76e4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9c731c8377de76e4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9c731c8377de76e4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9c731c8377de76e4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9c731c8377de76e4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9c731c8377de76e4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9c731c8377de76e4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9c731c8377de76e4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9c731c8377de76e4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9c731c8377de76e4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9c731c8377de76e4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9c731c8377de76e4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9c731c8377de76e4)]
    fn reference_9c731c8377de76e4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9c731c8377de76e4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b115901a23a53941(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B115901A23A53941,
        GROUP_NAME,
        "count_rust_cfnetwork_8_0_100_b115901a23a53941"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b115901a23a53941)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b115901a23a53941)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b115901a23a53941)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b115901a23a53941)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b115901a23a53941)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b115901a23a53941)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b115901a23a53941)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b115901a23a53941)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b115901a23a53941)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b115901a23a53941)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b115901a23a53941)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b115901a23a53941)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b115901a23a53941)]
    fn rust_b115901a23a53941(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b115901a23a53941"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b115901a23a53941(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B115901A23A53941,
        GROUP_NAME,
        "count_rust_cfnetwork_8_0_100_b115901a23a53941"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b115901a23a53941)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b115901a23a53941)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b115901a23a53941)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b115901a23a53941)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b115901a23a53941)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b115901a23a53941)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b115901a23a53941)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b115901a23a53941)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b115901a23a53941)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b115901a23a53941)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b115901a23a53941)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b115901a23a53941)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b115901a23a53941)]
    fn reference_b115901a23a53941(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b115901a23a53941"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c447fb8379396d01(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C447FB8379396D01,
        GROUP_NAME,
        "count_rust_cfnetwork_0_100_darwin_c447fb8379396d01"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c447fb8379396d01)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c447fb8379396d01)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c447fb8379396d01)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c447fb8379396d01)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c447fb8379396d01)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c447fb8379396d01)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c447fb8379396d01)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c447fb8379396d01)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c447fb8379396d01)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c447fb8379396d01)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c447fb8379396d01)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c447fb8379396d01)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c447fb8379396d01)]
    fn rust_c447fb8379396d01(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c447fb8379396d01"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c447fb8379396d01(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C447FB8379396D01,
        GROUP_NAME,
        "count_rust_cfnetwork_0_100_darwin_c447fb8379396d01"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c447fb8379396d01)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c447fb8379396d01)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c447fb8379396d01)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c447fb8379396d01)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c447fb8379396d01)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c447fb8379396d01)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c447fb8379396d01)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c447fb8379396d01)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c447fb8379396d01)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c447fb8379396d01)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c447fb8379396d01)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c447fb8379396d01)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c447fb8379396d01)]
    fn reference_c447fb8379396d01(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c447fb8379396d01"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_caab884e2c961567(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CAAB884E2C961567,
        GROUP_NAME,
        "count_rust_cfnetwork_0_100_darwin_caab884e2c961567"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_caab884e2c961567)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_caab884e2c961567)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_caab884e2c961567)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_caab884e2c961567)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_caab884e2c961567)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_caab884e2c961567)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_caab884e2c961567)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_caab884e2c961567)]
    #[bench::space_run(args = (8usize), setup = setup_rust_caab884e2c961567)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_caab884e2c961567)]
    #[bench::alternating(args = (10usize), setup = setup_rust_caab884e2c961567)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_caab884e2c961567)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_caab884e2c961567)]
    fn rust_caab884e2c961567(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_caab884e2c961567"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_caab884e2c961567(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CAAB884E2C961567,
        GROUP_NAME,
        "count_rust_cfnetwork_0_100_darwin_caab884e2c961567"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_caab884e2c961567)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_caab884e2c961567)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_caab884e2c961567)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_caab884e2c961567)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_caab884e2c961567)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_caab884e2c961567)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_caab884e2c961567)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_caab884e2c961567)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_caab884e2c961567)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_caab884e2c961567)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_caab884e2c961567)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_caab884e2c961567)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_caab884e2c961567)]
    fn reference_caab884e2c961567(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_caab884e2c961567"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d10150039ee5a392(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D10150039EE5A392,
        GROUP_NAME,
        "count_rust_cfnetwork_0_100_darwin_d10150039ee5a392"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d10150039ee5a392)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d10150039ee5a392)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d10150039ee5a392)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d10150039ee5a392)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d10150039ee5a392)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d10150039ee5a392)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d10150039ee5a392)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d10150039ee5a392)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d10150039ee5a392)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d10150039ee5a392)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d10150039ee5a392)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d10150039ee5a392)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d10150039ee5a392)]
    fn rust_d10150039ee5a392(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d10150039ee5a392"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d10150039ee5a392(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D10150039EE5A392,
        GROUP_NAME,
        "count_rust_cfnetwork_0_100_darwin_d10150039ee5a392"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d10150039ee5a392)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d10150039ee5a392)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d10150039ee5a392)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d10150039ee5a392)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d10150039ee5a392)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d10150039ee5a392)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d10150039ee5a392)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d10150039ee5a392)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d10150039ee5a392)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d10150039ee5a392)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d10150039ee5a392)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d10150039ee5a392)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d10150039ee5a392)]
    fn reference_d10150039ee5a392(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d10150039ee5a392"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec64e9a6388419be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EC64E9A6388419BE,
        GROUP_NAME,
        "count_rust_cfnetwork_8_0_100_ec64e9a6388419be"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ec64e9a6388419be)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec64e9a6388419be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec64e9a6388419be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec64e9a6388419be)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec64e9a6388419be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec64e9a6388419be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec64e9a6388419be)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec64e9a6388419be)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec64e9a6388419be)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec64e9a6388419be)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec64e9a6388419be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec64e9a6388419be)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec64e9a6388419be)]
    fn rust_ec64e9a6388419be(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec64e9a6388419be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec64e9a6388419be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC64E9A6388419BE,
        GROUP_NAME,
        "count_rust_cfnetwork_8_0_100_ec64e9a6388419be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec64e9a6388419be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec64e9a6388419be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec64e9a6388419be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec64e9a6388419be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec64e9a6388419be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec64e9a6388419be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec64e9a6388419be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec64e9a6388419be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec64e9a6388419be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec64e9a6388419be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec64e9a6388419be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec64e9a6388419be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec64e9a6388419be)]
    fn reference_ec64e9a6388419be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec64e9a6388419be"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fa2f2a9726ac957e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FA2F2A9726AC957E,
        GROUP_NAME,
        "count_rust_cfnetwork_0_100_darwin_fa2f2a9726ac957e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fa2f2a9726ac957e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fa2f2a9726ac957e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fa2f2a9726ac957e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fa2f2a9726ac957e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fa2f2a9726ac957e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fa2f2a9726ac957e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fa2f2a9726ac957e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fa2f2a9726ac957e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fa2f2a9726ac957e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fa2f2a9726ac957e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fa2f2a9726ac957e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fa2f2a9726ac957e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fa2f2a9726ac957e)]
    fn rust_fa2f2a9726ac957e(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fa2f2a9726ac957e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fa2f2a9726ac957e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FA2F2A9726AC957E,
        GROUP_NAME,
        "count_rust_cfnetwork_0_100_darwin_fa2f2a9726ac957e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fa2f2a9726ac957e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fa2f2a9726ac957e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fa2f2a9726ac957e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fa2f2a9726ac957e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fa2f2a9726ac957e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fa2f2a9726ac957e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fa2f2a9726ac957e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fa2f2a9726ac957e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fa2f2a9726ac957e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fa2f2a9726ac957e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fa2f2a9726ac957e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fa2f2a9726ac957e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fa2f2a9726ac957e)]
    fn reference_fa2f2a9726ac957e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fa2f2a9726ac957e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_026abdbc0bc18df0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_026ABDBC0BC18DF0,
        GROUP_NAME,
        "count_rust_fb_0_300_026abdbc0bc18df0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_026abdbc0bc18df0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_026abdbc0bc18df0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_026abdbc0bc18df0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_026abdbc0bc18df0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_026abdbc0bc18df0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_026abdbc0bc18df0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_026abdbc0bc18df0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_026abdbc0bc18df0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_026abdbc0bc18df0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_026abdbc0bc18df0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_026abdbc0bc18df0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_026abdbc0bc18df0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_026abdbc0bc18df0)]
    fn rust_026abdbc0bc18df0(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_026abdbc0bc18df0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_026abdbc0bc18df0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_026ABDBC0BC18DF0,
        GROUP_NAME,
        "count_rust_fb_0_300_026abdbc0bc18df0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_026abdbc0bc18df0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_026abdbc0bc18df0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_026abdbc0bc18df0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_026abdbc0bc18df0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_026abdbc0bc18df0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_026abdbc0bc18df0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_026abdbc0bc18df0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_026abdbc0bc18df0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_026abdbc0bc18df0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_026abdbc0bc18df0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_026abdbc0bc18df0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_026abdbc0bc18df0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_026abdbc0bc18df0)]
    fn reference_026abdbc0bc18df0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_026abdbc0bc18df0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_100f1a2e563c5f4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_100F1A2E563C5F4E,
        GROUP_NAME,
        "count_rust_cfnetwork_0_100_darwin_100f1a2e563c5f4e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_100f1a2e563c5f4e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_100f1a2e563c5f4e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_100f1a2e563c5f4e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_100f1a2e563c5f4e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_100f1a2e563c5f4e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_100f1a2e563c5f4e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_100f1a2e563c5f4e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_100f1a2e563c5f4e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_100f1a2e563c5f4e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_100f1a2e563c5f4e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_100f1a2e563c5f4e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_100f1a2e563c5f4e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_100f1a2e563c5f4e)]
    fn rust_100f1a2e563c5f4e(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_100f1a2e563c5f4e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_100f1a2e563c5f4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_100F1A2E563C5F4E,
        GROUP_NAME,
        "count_rust_cfnetwork_0_100_darwin_100f1a2e563c5f4e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_100f1a2e563c5f4e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_100f1a2e563c5f4e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_100f1a2e563c5f4e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_100f1a2e563c5f4e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_100f1a2e563c5f4e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_100f1a2e563c5f4e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_100f1a2e563c5f4e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_100f1a2e563c5f4e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_100f1a2e563c5f4e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_100f1a2e563c5f4e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_100f1a2e563c5f4e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_100f1a2e563c5f4e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_100f1a2e563c5f4e)]
    fn reference_100f1a2e563c5f4e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_100f1a2e563c5f4e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2e6de4d3a32be1e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2E6DE4D3A32BE1E3,
        GROUP_NAME,
        "count_rust_4d_0_6_5a_2e6de4d3a32be1e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2e6de4d3a32be1e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2e6de4d3a32be1e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2e6de4d3a32be1e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2e6de4d3a32be1e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2e6de4d3a32be1e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2e6de4d3a32be1e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2e6de4d3a32be1e3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2e6de4d3a32be1e3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2e6de4d3a32be1e3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2e6de4d3a32be1e3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2e6de4d3a32be1e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2e6de4d3a32be1e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2e6de4d3a32be1e3)]
    fn rust_2e6de4d3a32be1e3(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2e6de4d3a32be1e3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2e6de4d3a32be1e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2E6DE4D3A32BE1E3,
        GROUP_NAME,
        "count_rust_4d_0_6_5a_2e6de4d3a32be1e3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2e6de4d3a32be1e3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2e6de4d3a32be1e3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2e6de4d3a32be1e3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2e6de4d3a32be1e3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2e6de4d3a32be1e3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2e6de4d3a32be1e3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2e6de4d3a32be1e3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2e6de4d3a32be1e3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2e6de4d3a32be1e3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2e6de4d3a32be1e3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2e6de4d3a32be1e3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2e6de4d3a32be1e3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2e6de4d3a32be1e3)]
    fn reference_2e6de4d3a32be1e3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2e6de4d3a32be1e3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_329a6fc5ecf2ba09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_329A6FC5ECF2BA09,
        GROUP_NAME,
        "count_rust_50_0_6_45_329a6fc5ecf2ba09"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_329a6fc5ecf2ba09)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_329a6fc5ecf2ba09)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_329a6fc5ecf2ba09)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_329a6fc5ecf2ba09)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_329a6fc5ecf2ba09)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_329a6fc5ecf2ba09)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_329a6fc5ecf2ba09)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_329a6fc5ecf2ba09)]
    #[bench::space_run(args = (8usize), setup = setup_rust_329a6fc5ecf2ba09)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_329a6fc5ecf2ba09)]
    #[bench::alternating(args = (10usize), setup = setup_rust_329a6fc5ecf2ba09)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_329a6fc5ecf2ba09)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_329a6fc5ecf2ba09)]
    fn rust_329a6fc5ecf2ba09(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_329a6fc5ecf2ba09"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_329a6fc5ecf2ba09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_329A6FC5ECF2BA09,
        GROUP_NAME,
        "count_rust_50_0_6_45_329a6fc5ecf2ba09"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_329a6fc5ecf2ba09)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_329a6fc5ecf2ba09)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_329a6fc5ecf2ba09)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_329a6fc5ecf2ba09)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_329a6fc5ecf2ba09)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_329a6fc5ecf2ba09)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_329a6fc5ecf2ba09)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_329a6fc5ecf2ba09)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_329a6fc5ecf2ba09)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_329a6fc5ecf2ba09)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_329a6fc5ecf2ba09)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_329a6fc5ecf2ba09)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_329a6fc5ecf2ba09)]
    fn reference_329a6fc5ecf2ba09(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_329a6fc5ecf2ba09"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_36ae9df5e05f3448(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_36AE9DF5E05F3448,
        GROUP_NAME,
        "count_rust_title_who_cis_36ae9df5e05f3448"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_36ae9df5e05f3448)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_36ae9df5e05f3448)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_36ae9df5e05f3448)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_36ae9df5e05f3448)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_36ae9df5e05f3448)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_36ae9df5e05f3448)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_36ae9df5e05f3448)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_36ae9df5e05f3448)]
    #[bench::space_run(args = (8usize), setup = setup_rust_36ae9df5e05f3448)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_36ae9df5e05f3448)]
    #[bench::alternating(args = (10usize), setup = setup_rust_36ae9df5e05f3448)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_36ae9df5e05f3448)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_36ae9df5e05f3448)]
    fn rust_36ae9df5e05f3448(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_36ae9df5e05f3448"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_36ae9df5e05f3448(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_36AE9DF5E05F3448,
        GROUP_NAME,
        "count_rust_title_who_cis_36ae9df5e05f3448"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_36ae9df5e05f3448)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_36ae9df5e05f3448)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_36ae9df5e05f3448)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_36ae9df5e05f3448)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_36ae9df5e05f3448)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_36ae9df5e05f3448)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_36ae9df5e05f3448)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_36ae9df5e05f3448)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_36ae9df5e05f3448)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_36ae9df5e05f3448)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_36ae9df5e05f3448)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_36ae9df5e05f3448)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_36ae9df5e05f3448)]
    fn reference_36ae9df5e05f3448(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_36ae9df5e05f3448"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_797936b497289f6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_797936B497289F6D,
        GROUP_NAME,
        "count_rust_creator_yen_vaw_797936b497289f6d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_797936b497289f6d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_797936b497289f6d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_797936b497289f6d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_797936b497289f6d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_797936b497289f6d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_797936b497289f6d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_797936b497289f6d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_797936b497289f6d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_797936b497289f6d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_797936b497289f6d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_797936b497289f6d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_797936b497289f6d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_797936b497289f6d)]
    fn rust_797936b497289f6d(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_797936b497289f6d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_797936b497289f6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_797936B497289F6D,
        GROUP_NAME,
        "count_rust_creator_yen_vaw_797936b497289f6d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_797936b497289f6d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_797936b497289f6d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_797936b497289f6d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_797936b497289f6d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_797936b497289f6d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_797936b497289f6d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_797936b497289f6d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_797936b497289f6d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_797936b497289f6d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_797936b497289f6d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_797936b497289f6d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_797936b497289f6d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_797936b497289f6d)]
    fn reference_797936b497289f6d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_797936b497289f6d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8f45272f3258965e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8F45272F3258965E,
        GROUP_NAME,
        "count_rust_author_ser_pes_8f45272f3258965e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8f45272f3258965e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8f45272f3258965e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8f45272f3258965e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8f45272f3258965e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8f45272f3258965e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8f45272f3258965e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8f45272f3258965e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8f45272f3258965e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8f45272f3258965e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8f45272f3258965e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8f45272f3258965e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8f45272f3258965e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8f45272f3258965e)]
    fn rust_8f45272f3258965e(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8f45272f3258965e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8f45272f3258965e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8F45272F3258965E,
        GROUP_NAME,
        "count_rust_author_ser_pes_8f45272f3258965e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8f45272f3258965e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8f45272f3258965e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8f45272f3258965e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8f45272f3258965e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8f45272f3258965e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8f45272f3258965e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8f45272f3258965e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8f45272f3258965e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8f45272f3258965e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8f45272f3258965e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8f45272f3258965e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8f45272f3258965e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8f45272f3258965e)]
    fn reference_8f45272f3258965e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8f45272f3258965e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9edddec81c9ec309(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9EDDDEC81C9EC309, GROUP_NAME, "count_rust_get_s_9edddec81c9ec309")]
    #[bench::empty(args = (0usize), setup = setup_rust_9edddec81c9ec309)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9edddec81c9ec309)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9edddec81c9ec309)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9edddec81c9ec309)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9edddec81c9ec309)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9edddec81c9ec309)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9edddec81c9ec309)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9edddec81c9ec309)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9edddec81c9ec309)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9edddec81c9ec309)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9edddec81c9ec309)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9edddec81c9ec309)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9edddec81c9ec309)]
    fn rust_9edddec81c9ec309(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9edddec81c9ec309"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9edddec81c9ec309(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9EDDDEC81C9EC309,
        GROUP_NAME,
        "count_rust_get_s_9edddec81c9ec309"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9edddec81c9ec309)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9edddec81c9ec309)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9edddec81c9ec309)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9edddec81c9ec309)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9edddec81c9ec309)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9edddec81c9ec309)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9edddec81c9ec309)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9edddec81c9ec309)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9edddec81c9ec309)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9edddec81c9ec309)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9edddec81c9ec309)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9edddec81c9ec309)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9edddec81c9ec309)]
    fn reference_9edddec81c9ec309(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9edddec81c9ec309"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ad5e42817490717f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AD5E42817490717F,
        GROUP_NAME,
        "count_rust_module_s_version_ad5e42817490717f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ad5e42817490717f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ad5e42817490717f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ad5e42817490717f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ad5e42817490717f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ad5e42817490717f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ad5e42817490717f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ad5e42817490717f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ad5e42817490717f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ad5e42817490717f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ad5e42817490717f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ad5e42817490717f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ad5e42817490717f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ad5e42817490717f)]
    fn rust_ad5e42817490717f(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ad5e42817490717f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad5e42817490717f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD5E42817490717F,
        GROUP_NAME,
        "count_rust_module_s_version_ad5e42817490717f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad5e42817490717f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad5e42817490717f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad5e42817490717f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad5e42817490717f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad5e42817490717f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad5e42817490717f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad5e42817490717f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad5e42817490717f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad5e42817490717f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad5e42817490717f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad5e42817490717f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad5e42817490717f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad5e42817490717f)]
    fn reference_ad5e42817490717f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad5e42817490717f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bbf8359e1af99e7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BBF8359E1AF99E7F,
        GROUP_NAME,
        "count_rust_n_s_0_2_bbf8359e1af99e7f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bbf8359e1af99e7f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bbf8359e1af99e7f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bbf8359e1af99e7f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bbf8359e1af99e7f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bbf8359e1af99e7f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bbf8359e1af99e7f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bbf8359e1af99e7f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bbf8359e1af99e7f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bbf8359e1af99e7f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bbf8359e1af99e7f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bbf8359e1af99e7f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bbf8359e1af99e7f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bbf8359e1af99e7f)]
    fn rust_bbf8359e1af99e7f(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bbf8359e1af99e7f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bbf8359e1af99e7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BBF8359E1AF99E7F,
        GROUP_NAME,
        "count_rust_n_s_0_2_bbf8359e1af99e7f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bbf8359e1af99e7f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bbf8359e1af99e7f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bbf8359e1af99e7f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bbf8359e1af99e7f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bbf8359e1af99e7f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bbf8359e1af99e7f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bbf8359e1af99e7f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bbf8359e1af99e7f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bbf8359e1af99e7f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bbf8359e1af99e7f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bbf8359e1af99e7f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bbf8359e1af99e7f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bbf8359e1af99e7f)]
    fn reference_bbf8359e1af99e7f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bbf8359e1af99e7f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cda9caae58d983d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CDA9CAAE58D983D7,
        GROUP_NAME,
        "count_rust_post_s_cda9caae58d983d7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cda9caae58d983d7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cda9caae58d983d7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cda9caae58d983d7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cda9caae58d983d7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cda9caae58d983d7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cda9caae58d983d7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cda9caae58d983d7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cda9caae58d983d7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cda9caae58d983d7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cda9caae58d983d7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cda9caae58d983d7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cda9caae58d983d7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cda9caae58d983d7)]
    fn rust_cda9caae58d983d7(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cda9caae58d983d7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cda9caae58d983d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CDA9CAAE58D983D7,
        GROUP_NAME,
        "count_rust_post_s_cda9caae58d983d7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cda9caae58d983d7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cda9caae58d983d7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cda9caae58d983d7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cda9caae58d983d7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cda9caae58d983d7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cda9caae58d983d7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cda9caae58d983d7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cda9caae58d983d7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cda9caae58d983d7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cda9caae58d983d7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cda9caae58d983d7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cda9caae58d983d7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cda9caae58d983d7)]
    fn reference_cda9caae58d983d7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cda9caae58d983d7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e8e77e4c3e0cf307(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E8E77E4C3E0CF307,
        GROUP_NAME,
        "count_rust_s_0_20_eval_e8e77e4c3e0cf307"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e8e77e4c3e0cf307)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e8e77e4c3e0cf307)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e8e77e4c3e0cf307)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e8e77e4c3e0cf307)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e8e77e4c3e0cf307)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e8e77e4c3e0cf307)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e8e77e4c3e0cf307)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e8e77e4c3e0cf307)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e8e77e4c3e0cf307)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e8e77e4c3e0cf307)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e8e77e4c3e0cf307)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e8e77e4c3e0cf307)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e8e77e4c3e0cf307)]
    fn rust_e8e77e4c3e0cf307(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e8e77e4c3e0cf307"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e8e77e4c3e0cf307(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E8E77E4C3E0CF307,
        GROUP_NAME,
        "count_rust_s_0_20_eval_e8e77e4c3e0cf307"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e8e77e4c3e0cf307)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e8e77e4c3e0cf307)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e8e77e4c3e0cf307)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e8e77e4c3e0cf307)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e8e77e4c3e0cf307)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e8e77e4c3e0cf307)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e8e77e4c3e0cf307)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e8e77e4c3e0cf307)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e8e77e4c3e0cf307)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e8e77e4c3e0cf307)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e8e77e4c3e0cf307)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e8e77e4c3e0cf307)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e8e77e4c3e0cf307)]
    fn reference_e8e77e4c3e0cf307(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e8e77e4c3e0cf307"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eda808f0b93e99ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EDA808F0B93E99CE,
        GROUP_NAME,
        "count_rust_google_0_50_web_eda808f0b93e99ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eda808f0b93e99ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eda808f0b93e99ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eda808f0b93e99ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eda808f0b93e99ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eda808f0b93e99ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eda808f0b93e99ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eda808f0b93e99ce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eda808f0b93e99ce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eda808f0b93e99ce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eda808f0b93e99ce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eda808f0b93e99ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eda808f0b93e99ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eda808f0b93e99ce)]
    fn rust_eda808f0b93e99ce(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eda808f0b93e99ce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eda808f0b93e99ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EDA808F0B93E99CE,
        GROUP_NAME,
        "count_rust_google_0_50_web_eda808f0b93e99ce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eda808f0b93e99ce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eda808f0b93e99ce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eda808f0b93e99ce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eda808f0b93e99ce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eda808f0b93e99ce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eda808f0b93e99ce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eda808f0b93e99ce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eda808f0b93e99ce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eda808f0b93e99ce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eda808f0b93e99ce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eda808f0b93e99ce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eda808f0b93e99ce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eda808f0b93e99ce)]
    fn reference_eda808f0b93e99ce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eda808f0b93e99ce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f7fe426491494d66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F7FE426491494D66,
        GROUP_NAME,
        "count_rust_request_s_f7fe426491494d66"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f7fe426491494d66)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f7fe426491494d66)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f7fe426491494d66)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f7fe426491494d66)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f7fe426491494d66)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f7fe426491494d66)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f7fe426491494d66)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f7fe426491494d66)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f7fe426491494d66)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f7fe426491494d66)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f7fe426491494d66)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f7fe426491494d66)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f7fe426491494d66)]
    fn rust_f7fe426491494d66(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f7fe426491494d66"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f7fe426491494d66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F7FE426491494D66,
        GROUP_NAME,
        "count_rust_request_s_f7fe426491494d66"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f7fe426491494d66)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f7fe426491494d66)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f7fe426491494d66)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f7fe426491494d66)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f7fe426491494d66)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f7fe426491494d66)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f7fe426491494d66)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f7fe426491494d66)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f7fe426491494d66)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f7fe426491494d66)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f7fe426491494d66)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f7fe426491494d66)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f7fe426491494d66)]
    fn reference_f7fe426491494d66(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f7fe426491494d66"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_072793972b811efb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_072793972B811EFB,
        GROUP_NAME,
        "count_rust_cfnetwork_8_0_100_072793972b811efb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_072793972b811efb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_072793972b811efb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_072793972b811efb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_072793972b811efb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_072793972b811efb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_072793972b811efb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_072793972b811efb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_072793972b811efb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_072793972b811efb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_072793972b811efb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_072793972b811efb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_072793972b811efb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_072793972b811efb)]
    fn rust_072793972b811efb(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_072793972b811efb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_072793972b811efb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_072793972B811EFB,
        GROUP_NAME,
        "count_rust_cfnetwork_8_0_100_072793972b811efb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_072793972b811efb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_072793972b811efb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_072793972b811efb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_072793972b811efb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_072793972b811efb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_072793972b811efb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_072793972b811efb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_072793972b811efb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_072793972b811efb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_072793972b811efb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_072793972b811efb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_072793972b811efb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_072793972b811efb)]
    fn reference_072793972b811efb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_072793972b811efb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0ed2658ee3177d2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0ED2658EE3177D2F,
        GROUP_NAME,
        "count_rust_cfnetwork_13_0_100_0ed2658ee3177d2f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0ed2658ee3177d2f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0ed2658ee3177d2f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0ed2658ee3177d2f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0ed2658ee3177d2f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0ed2658ee3177d2f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0ed2658ee3177d2f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0ed2658ee3177d2f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0ed2658ee3177d2f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0ed2658ee3177d2f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0ed2658ee3177d2f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0ed2658ee3177d2f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0ed2658ee3177d2f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0ed2658ee3177d2f)]
    fn rust_0ed2658ee3177d2f(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0ed2658ee3177d2f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0ed2658ee3177d2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0ED2658EE3177D2F,
        GROUP_NAME,
        "count_rust_cfnetwork_13_0_100_0ed2658ee3177d2f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0ed2658ee3177d2f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0ed2658ee3177d2f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0ed2658ee3177d2f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0ed2658ee3177d2f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0ed2658ee3177d2f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0ed2658ee3177d2f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0ed2658ee3177d2f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0ed2658ee3177d2f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0ed2658ee3177d2f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0ed2658ee3177d2f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0ed2658ee3177d2f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0ed2658ee3177d2f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0ed2658ee3177d2f)]
    fn reference_0ed2658ee3177d2f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0ed2658ee3177d2f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1ca0ab1e16396cd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1CA0AB1E16396CD0,
        GROUP_NAME,
        "count_rust_cfnetwork_8_0_100_1ca0ab1e16396cd0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1ca0ab1e16396cd0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1ca0ab1e16396cd0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1ca0ab1e16396cd0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1ca0ab1e16396cd0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1ca0ab1e16396cd0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1ca0ab1e16396cd0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1ca0ab1e16396cd0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1ca0ab1e16396cd0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1ca0ab1e16396cd0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1ca0ab1e16396cd0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1ca0ab1e16396cd0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1ca0ab1e16396cd0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1ca0ab1e16396cd0)]
    fn rust_1ca0ab1e16396cd0(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1ca0ab1e16396cd0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1ca0ab1e16396cd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1CA0AB1E16396CD0,
        GROUP_NAME,
        "count_rust_cfnetwork_8_0_100_1ca0ab1e16396cd0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1ca0ab1e16396cd0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1ca0ab1e16396cd0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1ca0ab1e16396cd0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1ca0ab1e16396cd0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1ca0ab1e16396cd0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1ca0ab1e16396cd0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1ca0ab1e16396cd0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1ca0ab1e16396cd0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1ca0ab1e16396cd0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1ca0ab1e16396cd0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1ca0ab1e16396cd0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1ca0ab1e16396cd0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1ca0ab1e16396cd0)]
    fn reference_1ca0ab1e16396cd0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1ca0ab1e16396cd0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1ed71db1d16bf864(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1ED71DB1D16BF864,
        GROUP_NAME,
        "count_rust_cfnetwork_8_0_100_1ed71db1d16bf864"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1ed71db1d16bf864)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1ed71db1d16bf864)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1ed71db1d16bf864)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1ed71db1d16bf864)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1ed71db1d16bf864)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1ed71db1d16bf864)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1ed71db1d16bf864)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1ed71db1d16bf864)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1ed71db1d16bf864)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1ed71db1d16bf864)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1ed71db1d16bf864)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1ed71db1d16bf864)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1ed71db1d16bf864)]
    fn rust_1ed71db1d16bf864(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1ed71db1d16bf864"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1ed71db1d16bf864(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1ED71DB1D16BF864,
        GROUP_NAME,
        "count_rust_cfnetwork_8_0_100_1ed71db1d16bf864"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1ed71db1d16bf864)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1ed71db1d16bf864)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1ed71db1d16bf864)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1ed71db1d16bf864)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1ed71db1d16bf864)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1ed71db1d16bf864)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1ed71db1d16bf864)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1ed71db1d16bf864)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1ed71db1d16bf864)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1ed71db1d16bf864)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1ed71db1d16bf864)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1ed71db1d16bf864)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1ed71db1d16bf864)]
    fn reference_1ed71db1d16bf864(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1ed71db1d16bf864"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2f4e530a0385c1dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2F4E530A0385C1DC,
        GROUP_NAME,
        "count_rust_cfnetwork_13_0_100_2f4e530a0385c1dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2f4e530a0385c1dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2f4e530a0385c1dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2f4e530a0385c1dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2f4e530a0385c1dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2f4e530a0385c1dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2f4e530a0385c1dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2f4e530a0385c1dc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2f4e530a0385c1dc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2f4e530a0385c1dc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2f4e530a0385c1dc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2f4e530a0385c1dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2f4e530a0385c1dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2f4e530a0385c1dc)]
    fn rust_2f4e530a0385c1dc(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2f4e530a0385c1dc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f4e530a0385c1dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F4E530A0385C1DC,
        GROUP_NAME,
        "count_rust_cfnetwork_13_0_100_2f4e530a0385c1dc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f4e530a0385c1dc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f4e530a0385c1dc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f4e530a0385c1dc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f4e530a0385c1dc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f4e530a0385c1dc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f4e530a0385c1dc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f4e530a0385c1dc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f4e530a0385c1dc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f4e530a0385c1dc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f4e530a0385c1dc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f4e530a0385c1dc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f4e530a0385c1dc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f4e530a0385c1dc)]
    fn reference_2f4e530a0385c1dc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f4e530a0385c1dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_38b8e493abc5286a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_38B8E493ABC5286A,
        GROUP_NAME,
        "count_rust_cfnetwork_13_0_100_38b8e493abc5286a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_38b8e493abc5286a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_38b8e493abc5286a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_38b8e493abc5286a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_38b8e493abc5286a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_38b8e493abc5286a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_38b8e493abc5286a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_38b8e493abc5286a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_38b8e493abc5286a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_38b8e493abc5286a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_38b8e493abc5286a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_38b8e493abc5286a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_38b8e493abc5286a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_38b8e493abc5286a)]
    fn rust_38b8e493abc5286a(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_38b8e493abc5286a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_38b8e493abc5286a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_38B8E493ABC5286A,
        GROUP_NAME,
        "count_rust_cfnetwork_13_0_100_38b8e493abc5286a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_38b8e493abc5286a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_38b8e493abc5286a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_38b8e493abc5286a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_38b8e493abc5286a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_38b8e493abc5286a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_38b8e493abc5286a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_38b8e493abc5286a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_38b8e493abc5286a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_38b8e493abc5286a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_38b8e493abc5286a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_38b8e493abc5286a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_38b8e493abc5286a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_38b8e493abc5286a)]
    fn reference_38b8e493abc5286a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_38b8e493abc5286a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3e95c2a62f9c1fac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3E95C2A62F9C1FAC,
        GROUP_NAME,
        "count_rust_cfnetwork_7_0_100_3e95c2a62f9c1fac"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3e95c2a62f9c1fac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3e95c2a62f9c1fac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3e95c2a62f9c1fac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3e95c2a62f9c1fac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3e95c2a62f9c1fac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3e95c2a62f9c1fac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3e95c2a62f9c1fac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3e95c2a62f9c1fac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3e95c2a62f9c1fac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3e95c2a62f9c1fac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3e95c2a62f9c1fac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3e95c2a62f9c1fac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3e95c2a62f9c1fac)]
    fn rust_3e95c2a62f9c1fac(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3e95c2a62f9c1fac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3e95c2a62f9c1fac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3E95C2A62F9C1FAC,
        GROUP_NAME,
        "count_rust_cfnetwork_7_0_100_3e95c2a62f9c1fac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3e95c2a62f9c1fac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3e95c2a62f9c1fac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3e95c2a62f9c1fac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3e95c2a62f9c1fac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3e95c2a62f9c1fac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3e95c2a62f9c1fac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3e95c2a62f9c1fac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3e95c2a62f9c1fac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3e95c2a62f9c1fac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3e95c2a62f9c1fac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3e95c2a62f9c1fac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3e95c2a62f9c1fac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3e95c2a62f9c1fac)]
    fn reference_3e95c2a62f9c1fac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3e95c2a62f9c1fac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3f882e1acd8bb435(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3F882E1ACD8BB435,
        GROUP_NAME,
        "count_rust_cfnetwork_11_0_100_3f882e1acd8bb435"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3f882e1acd8bb435)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3f882e1acd8bb435)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3f882e1acd8bb435)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3f882e1acd8bb435)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3f882e1acd8bb435)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3f882e1acd8bb435)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3f882e1acd8bb435)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3f882e1acd8bb435)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3f882e1acd8bb435)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3f882e1acd8bb435)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3f882e1acd8bb435)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3f882e1acd8bb435)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3f882e1acd8bb435)]
    fn rust_3f882e1acd8bb435(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3f882e1acd8bb435"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3f882e1acd8bb435(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3F882E1ACD8BB435,
        GROUP_NAME,
        "count_rust_cfnetwork_11_0_100_3f882e1acd8bb435"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3f882e1acd8bb435)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3f882e1acd8bb435)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3f882e1acd8bb435)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3f882e1acd8bb435)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3f882e1acd8bb435)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3f882e1acd8bb435)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3f882e1acd8bb435)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3f882e1acd8bb435)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3f882e1acd8bb435)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3f882e1acd8bb435)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3f882e1acd8bb435)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3f882e1acd8bb435)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3f882e1acd8bb435)]
    fn reference_3f882e1acd8bb435(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3f882e1acd8bb435"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_41fb435ead0a3125(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_41FB435EAD0A3125,
        GROUP_NAME,
        "count_rust_cfnetwork_8_0_100_41fb435ead0a3125"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_41fb435ead0a3125)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_41fb435ead0a3125)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_41fb435ead0a3125)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_41fb435ead0a3125)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_41fb435ead0a3125)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_41fb435ead0a3125)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_41fb435ead0a3125)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_41fb435ead0a3125)]
    #[bench::space_run(args = (8usize), setup = setup_rust_41fb435ead0a3125)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_41fb435ead0a3125)]
    #[bench::alternating(args = (10usize), setup = setup_rust_41fb435ead0a3125)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_41fb435ead0a3125)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_41fb435ead0a3125)]
    fn rust_41fb435ead0a3125(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_41fb435ead0a3125"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_41fb435ead0a3125(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_41FB435EAD0A3125,
        GROUP_NAME,
        "count_rust_cfnetwork_8_0_100_41fb435ead0a3125"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_41fb435ead0a3125)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_41fb435ead0a3125)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_41fb435ead0a3125)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_41fb435ead0a3125)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_41fb435ead0a3125)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_41fb435ead0a3125)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_41fb435ead0a3125)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_41fb435ead0a3125)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_41fb435ead0a3125)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_41fb435ead0a3125)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_41fb435ead0a3125)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_41fb435ead0a3125)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_41fb435ead0a3125)]
    fn reference_41fb435ead0a3125(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_41fb435ead0a3125"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_44b03c57dc77e81d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_44B03C57DC77E81D,
        GROUP_NAME,
        "count_rust_cfnetwork_12_0_100_44b03c57dc77e81d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_44b03c57dc77e81d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_44b03c57dc77e81d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_44b03c57dc77e81d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_44b03c57dc77e81d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_44b03c57dc77e81d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_44b03c57dc77e81d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_44b03c57dc77e81d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_44b03c57dc77e81d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_44b03c57dc77e81d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_44b03c57dc77e81d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_44b03c57dc77e81d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_44b03c57dc77e81d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_44b03c57dc77e81d)]
    fn rust_44b03c57dc77e81d(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_44b03c57dc77e81d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_44b03c57dc77e81d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_44B03C57DC77E81D,
        GROUP_NAME,
        "count_rust_cfnetwork_12_0_100_44b03c57dc77e81d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_44b03c57dc77e81d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_44b03c57dc77e81d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_44b03c57dc77e81d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_44b03c57dc77e81d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_44b03c57dc77e81d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_44b03c57dc77e81d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_44b03c57dc77e81d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_44b03c57dc77e81d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_44b03c57dc77e81d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_44b03c57dc77e81d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_44b03c57dc77e81d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_44b03c57dc77e81d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_44b03c57dc77e81d)]
    fn reference_44b03c57dc77e81d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_44b03c57dc77e81d"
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
                criterion::BenchmarkId::new(RUST_973C4D5050109C11.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_973c4d5050109c11(regime);
                    bencher.iter(|| rust_973c4d5050109c11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_973C4D5050109C11.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_973c4d5050109c11(regime);
                    bencher.iter(|| reference_973c4d5050109c11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9C731C8377DE76E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9c731c8377de76e4(regime);
                    bencher.iter(|| rust_9c731c8377de76e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9C731C8377DE76E4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9c731c8377de76e4(regime);
                    bencher.iter(|| reference_9c731c8377de76e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B115901A23A53941.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b115901a23a53941(regime);
                    bencher.iter(|| rust_b115901a23a53941(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B115901A23A53941.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b115901a23a53941(regime);
                    bencher.iter(|| reference_b115901a23a53941(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C447FB8379396D01.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c447fb8379396d01(regime);
                    bencher.iter(|| rust_c447fb8379396d01(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C447FB8379396D01.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c447fb8379396d01(regime);
                    bencher.iter(|| reference_c447fb8379396d01(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CAAB884E2C961567.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_caab884e2c961567(regime);
                    bencher.iter(|| rust_caab884e2c961567(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CAAB884E2C961567.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_caab884e2c961567(regime);
                    bencher.iter(|| reference_caab884e2c961567(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D10150039EE5A392.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d10150039ee5a392(regime);
                    bencher.iter(|| rust_d10150039ee5a392(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D10150039EE5A392.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d10150039ee5a392(regime);
                    bencher.iter(|| reference_d10150039ee5a392(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC64E9A6388419BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec64e9a6388419be(regime);
                    bencher.iter(|| rust_ec64e9a6388419be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC64E9A6388419BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec64e9a6388419be(regime);
                    bencher.iter(|| reference_ec64e9a6388419be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FA2F2A9726AC957E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fa2f2a9726ac957e(regime);
                    bencher.iter(|| rust_fa2f2a9726ac957e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FA2F2A9726AC957E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fa2f2a9726ac957e(regime);
                    bencher.iter(|| reference_fa2f2a9726ac957e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_026ABDBC0BC18DF0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_026abdbc0bc18df0(regime);
                    bencher.iter(|| rust_026abdbc0bc18df0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_026ABDBC0BC18DF0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_026abdbc0bc18df0(regime);
                    bencher.iter(|| reference_026abdbc0bc18df0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_100F1A2E563C5F4E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_100f1a2e563c5f4e(regime);
                    bencher.iter(|| rust_100f1a2e563c5f4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_100F1A2E563C5F4E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_100f1a2e563c5f4e(regime);
                    bencher.iter(|| reference_100f1a2e563c5f4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2E6DE4D3A32BE1E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2e6de4d3a32be1e3(regime);
                    bencher.iter(|| rust_2e6de4d3a32be1e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2E6DE4D3A32BE1E3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2e6de4d3a32be1e3(regime);
                    bencher.iter(|| reference_2e6de4d3a32be1e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_329A6FC5ECF2BA09.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_329a6fc5ecf2ba09(regime);
                    bencher.iter(|| rust_329a6fc5ecf2ba09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_329A6FC5ECF2BA09.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_329a6fc5ecf2ba09(regime);
                    bencher.iter(|| reference_329a6fc5ecf2ba09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_36AE9DF5E05F3448.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_36ae9df5e05f3448(regime);
                    bencher.iter(|| rust_36ae9df5e05f3448(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_36AE9DF5E05F3448.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_36ae9df5e05f3448(regime);
                    bencher.iter(|| reference_36ae9df5e05f3448(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_797936B497289F6D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_797936b497289f6d(regime);
                    bencher.iter(|| rust_797936b497289f6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_797936B497289F6D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_797936b497289f6d(regime);
                    bencher.iter(|| reference_797936b497289f6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8F45272F3258965E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8f45272f3258965e(regime);
                    bencher.iter(|| rust_8f45272f3258965e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8F45272F3258965E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8f45272f3258965e(regime);
                    bencher.iter(|| reference_8f45272f3258965e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9EDDDEC81C9EC309.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9edddec81c9ec309(regime);
                    bencher.iter(|| rust_9edddec81c9ec309(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9EDDDEC81C9EC309.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9edddec81c9ec309(regime);
                    bencher.iter(|| reference_9edddec81c9ec309(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AD5E42817490717F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ad5e42817490717f(regime);
                    bencher.iter(|| rust_ad5e42817490717f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD5E42817490717F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad5e42817490717f(regime);
                    bencher.iter(|| reference_ad5e42817490717f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BBF8359E1AF99E7F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bbf8359e1af99e7f(regime);
                    bencher.iter(|| rust_bbf8359e1af99e7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BBF8359E1AF99E7F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bbf8359e1af99e7f(regime);
                    bencher.iter(|| reference_bbf8359e1af99e7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CDA9CAAE58D983D7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cda9caae58d983d7(regime);
                    bencher.iter(|| rust_cda9caae58d983d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CDA9CAAE58D983D7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cda9caae58d983d7(regime);
                    bencher.iter(|| reference_cda9caae58d983d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E8E77E4C3E0CF307.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e8e77e4c3e0cf307(regime);
                    bencher.iter(|| rust_e8e77e4c3e0cf307(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E8E77E4C3E0CF307.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e8e77e4c3e0cf307(regime);
                    bencher.iter(|| reference_e8e77e4c3e0cf307(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EDA808F0B93E99CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eda808f0b93e99ce(regime);
                    bencher.iter(|| rust_eda808f0b93e99ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EDA808F0B93E99CE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eda808f0b93e99ce(regime);
                    bencher.iter(|| reference_eda808f0b93e99ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F7FE426491494D66.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f7fe426491494d66(regime);
                    bencher.iter(|| rust_f7fe426491494d66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F7FE426491494D66.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f7fe426491494d66(regime);
                    bencher.iter(|| reference_f7fe426491494d66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_072793972B811EFB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_072793972b811efb(regime);
                    bencher.iter(|| rust_072793972b811efb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_072793972B811EFB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_072793972b811efb(regime);
                    bencher.iter(|| reference_072793972b811efb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0ED2658EE3177D2F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0ed2658ee3177d2f(regime);
                    bencher.iter(|| rust_0ed2658ee3177d2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0ED2658EE3177D2F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0ed2658ee3177d2f(regime);
                    bencher.iter(|| reference_0ed2658ee3177d2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1CA0AB1E16396CD0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1ca0ab1e16396cd0(regime);
                    bencher.iter(|| rust_1ca0ab1e16396cd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1CA0AB1E16396CD0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1ca0ab1e16396cd0(regime);
                    bencher.iter(|| reference_1ca0ab1e16396cd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1ED71DB1D16BF864.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1ed71db1d16bf864(regime);
                    bencher.iter(|| rust_1ed71db1d16bf864(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1ED71DB1D16BF864.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1ed71db1d16bf864(regime);
                    bencher.iter(|| reference_1ed71db1d16bf864(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2F4E530A0385C1DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2f4e530a0385c1dc(regime);
                    bencher.iter(|| rust_2f4e530a0385c1dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F4E530A0385C1DC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f4e530a0385c1dc(regime);
                    bencher.iter(|| reference_2f4e530a0385c1dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_38B8E493ABC5286A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_38b8e493abc5286a(regime);
                    bencher.iter(|| rust_38b8e493abc5286a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_38B8E493ABC5286A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_38b8e493abc5286a(regime);
                    bencher.iter(|| reference_38b8e493abc5286a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3E95C2A62F9C1FAC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3e95c2a62f9c1fac(regime);
                    bencher.iter(|| rust_3e95c2a62f9c1fac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3E95C2A62F9C1FAC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3e95c2a62f9c1fac(regime);
                    bencher.iter(|| reference_3e95c2a62f9c1fac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3F882E1ACD8BB435.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3f882e1acd8bb435(regime);
                    bencher.iter(|| rust_3f882e1acd8bb435(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3F882E1ACD8BB435.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3f882e1acd8bb435(regime);
                    bencher.iter(|| reference_3f882e1acd8bb435(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_41FB435EAD0A3125.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_41fb435ead0a3125(regime);
                    bencher.iter(|| rust_41fb435ead0a3125(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_41FB435EAD0A3125.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_41fb435ead0a3125(regime);
                    bencher.iter(|| reference_41fb435ead0a3125(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_44B03C57DC77E81D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_44b03c57dc77e81d(regime);
                    bencher.iter(|| rust_44b03c57dc77e81d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_44B03C57DC77E81D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_44b03c57dc77e81d(regime);
                    bencher.iter(|| reference_44b03c57dc77e81d(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_973C4D5050109C11 , REFERENCE_973C4D5050109C11 , RUST_9C731C8377DE76E4 , REFERENCE_9C731C8377DE76E4 , RUST_B115901A23A53941 , REFERENCE_B115901A23A53941 , RUST_C447FB8379396D01 , REFERENCE_C447FB8379396D01 , RUST_CAAB884E2C961567 , REFERENCE_CAAB884E2C961567 , RUST_D10150039EE5A392 , REFERENCE_D10150039EE5A392 , RUST_EC64E9A6388419BE , REFERENCE_EC64E9A6388419BE , RUST_FA2F2A9726AC957E , REFERENCE_FA2F2A9726AC957E , RUST_026ABDBC0BC18DF0 , REFERENCE_026ABDBC0BC18DF0 , RUST_100F1A2E563C5F4E , REFERENCE_100F1A2E563C5F4E , RUST_2E6DE4D3A32BE1E3 , REFERENCE_2E6DE4D3A32BE1E3 , RUST_329A6FC5ECF2BA09 , REFERENCE_329A6FC5ECF2BA09 , RUST_36AE9DF5E05F3448 , REFERENCE_36AE9DF5E05F3448 , RUST_797936B497289F6D , REFERENCE_797936B497289F6D , RUST_8F45272F3258965E , REFERENCE_8F45272F3258965E , RUST_9EDDDEC81C9EC309 , REFERENCE_9EDDDEC81C9EC309 , RUST_AD5E42817490717F , REFERENCE_AD5E42817490717F , RUST_BBF8359E1AF99E7F , REFERENCE_BBF8359E1AF99E7F , RUST_CDA9CAAE58D983D7 , REFERENCE_CDA9CAAE58D983D7 , RUST_E8E77E4C3E0CF307 , REFERENCE_E8E77E4C3E0CF307 , RUST_EDA808F0B93E99CE , REFERENCE_EDA808F0B93E99CE , RUST_F7FE426491494D66 , REFERENCE_F7FE426491494D66 , RUST_072793972B811EFB , REFERENCE_072793972B811EFB , RUST_0ED2658EE3177D2F , REFERENCE_0ED2658EE3177D2F , RUST_1CA0AB1E16396CD0 , REFERENCE_1CA0AB1E16396CD0 , RUST_1ED71DB1D16BF864 , REFERENCE_1ED71DB1D16BF864 , RUST_2F4E530A0385C1DC , REFERENCE_2F4E530A0385C1DC , RUST_38B8E493ABC5286A , REFERENCE_38B8E493ABC5286A , RUST_3E95C2A62F9C1FAC , REFERENCE_3E95C2A62F9C1FAC , RUST_3F882E1ACD8BB435 , REFERENCE_3F882E1ACD8BB435 , RUST_41FB435EAD0A3125 , REFERENCE_41FB435EAD0A3125 , RUST_44B03C57DC77E81D , REFERENCE_44B03C57DC77E81D] , } , } ,);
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
