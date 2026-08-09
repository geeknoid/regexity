//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_capture_ascii_000";
regexity::regex!(Native0, "(XBLWP7)", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(XBLWP7)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(PlayStation Vita)", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(PlayStation Vita)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(PRTG Network Monitor)", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(PRTG Network Monitor)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(Decentr)", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(Decentr)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "(Chromium GOST)", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(Chromium GOST)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "(Nextcloud)", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(Nextcloud)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "(Symbian/3)", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(Symbian/3)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "(espn\\.go)", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(espn\\.go)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "(Windows NT 5\\.0)", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(Windows NT 5\\.0)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "(Windows 10)", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "(Windows 10)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "(audioboom\\.com)", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "(audioboom\\.com)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "(PlayStation Portable)", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "(PlayStation Portable)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "(Avant)", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "(Avant)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "(Qaxbrowser)", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "(Qaxbrowser)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "(Talon)", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "(Talon)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "(Windows NT 10\\.0)", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "(Windows NT 10\\.0)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "(Dreamcast)", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "(Dreamcast)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "(GoogleTV)", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "(GoogleTV)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "(Sparrow)", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "(Sparrow)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "(Windows NT 6\\.3; ARM;)", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "(Windows NT 6\\.3; ARM;)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "(Windows NT 6\\.2; ARM;)", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "(Windows NT 6\\.2; ARM;)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "(QtCarBrowser)", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "(QtCarBrowser)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "(\\(StatusCake\\))", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "(\\(StatusCake\\))", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "(MeeGo)", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "(MeeGo)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "(Nintendo 3DS)", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "(Nintendo 3DS)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "(Win 9x 4\\.90)", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "(Win 9x 4\\.90)", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "( -I\\$\\(INST_ARCHLIB\\))", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "( -I\\$\\(INST_ARCHLIB\\))", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "( \"-I\\$\\(INST_LIB\\)\")", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "( \"-I\\$\\(INST_LIB\\)\")", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "(S3Gof3r)", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "(S3Gof3r)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "(espnradio\\.com)", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "(espnradio\\.com)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "(Teleca)", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "(Teleca)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "(Download Master)", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "(Download Master)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2266usize,
        id: "04b828b6c0feefd0",
        pattern: "(XBLWP7)",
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
        index: 2097usize,
        id: "0e5a8c1e43a01746",
        pattern: "(PlayStation Vita)",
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
        index: 2084usize,
        id: "0e96e9f3cfa648eb",
        pattern: "(PRTG Network Monitor)",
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
        index: 1913usize,
        id: "22ec005eb26bb763",
        pattern: "(Decentr)",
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
        index: 1892usize,
        id: "28193412dc12fc3f",
        pattern: "(Chromium GOST)",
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
        index: 2046usize,
        id: "3f45a2adb4f8a71e",
        pattern: "(Nextcloud)",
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
        index: 2171usize,
        id: "4c93b999882b0785",
        pattern: "(Symbian/3)",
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
        index: 3045usize,
        id: "68816964bb37ed20",
        pattern: "(espn\\.go)",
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
        index: 2257usize,
        id: "8181ec993b45d2a4",
        pattern: "(Windows NT 5\\.0)",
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
        index: 2253usize,
        id: "87a5b81c992cfb9c",
        pattern: "(Windows 10)",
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
        index: 3007usize,
        id: "9bfe34cd3bdf05a6",
        pattern: "(audioboom\\.com)",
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
        index: 2096usize,
        id: "9dbc9adf52bbf155",
        pattern: "(PlayStation Portable)",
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
        index: 1838usize,
        id: "aa295e070f8f4bcc",
        pattern: "(Avant)",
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
        index: 2113usize,
        id: "ad60648de1c61b40",
        pattern: "(Qaxbrowser)",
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
        index: 2180usize,
        id: "b0872e4ee20c0e34",
        pattern: "(Talon)",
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
        index: 2256usize,
        id: "b0f64b589c5209c6",
        pattern: "(Windows NT 10\\.0)",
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
        index: 1917usize,
        id: "b391ba505cfea0f4",
        pattern: "(Dreamcast)",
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
        index: 1963usize,
        id: "b65fbf17c54a1d6d",
        pattern: "(GoogleTV)",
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
        index: 2169usize,
        id: "b85094eef5bf3b34",
        pattern: "(Sparrow)",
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
        index: 2259usize,
        id: "c90d0ba1ffc0a8e6",
        pattern: "(Windows NT 6\\.3; ARM;)",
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
        index: 2258usize,
        id: "cb93d4004405e253",
        pattern: "(Windows NT 6\\.2; ARM;)",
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
        index: 2114usize,
        id: "cbb08155b2f6a997",
        pattern: "(QtCarBrowser)",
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
        index: 2595usize,
        id: "cc551e27ca3e4a69",
        pattern: "(\\(StatusCake\\))",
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
        index: 2026usize,
        id: "cdf6f627dae74cd9",
        pattern: "(MeeGo)",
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
        index: 2047usize,
        id: "ce399f12df4f45cd",
        pattern: "(Nintendo 3DS)",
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
        index: 2245usize,
        id: "d436930fbe4db132",
        pattern: "(Win 9x 4\\.90)",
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
        index: 493usize,
        id: "d486e55a83468c8f",
        pattern: "( -I\\$\\(INST_ARCHLIB\\))",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/testdist/MI-EUMM/inc/Module/Install/Makefile.pm",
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
        index: 489usize,
        id: "d7438568d0275861",
        pattern: "( \"-I\\$\\(INST_LIB\\)\")",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/testdist/MI-EUMM/inc/Module/Install/Makefile.pm",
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
        index: 2143usize,
        id: "dadf03fde6d733f1",
        pattern: "(S3Gof3r)",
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
        index: 3046usize,
        id: "e2a396ac48766f72",
        pattern: "(espnradio\\.com)",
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
        index: 2181usize,
        id: "e552253236b16aea",
        pattern: "(Teleca)",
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
        index: 1916usize,
        id: "e6f4982aaa0c9ff2",
        pattern: "(Download Master)",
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
    fn setup_rust_04b828b6c0feefd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_04B828B6C0FEEFD0,
        GROUP_NAME,
        "count_rust_xblwp7_04b828b6c0feefd0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_04b828b6c0feefd0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_04b828b6c0feefd0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_04b828b6c0feefd0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_04b828b6c0feefd0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_04b828b6c0feefd0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_04b828b6c0feefd0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_04b828b6c0feefd0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_04b828b6c0feefd0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_04b828b6c0feefd0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_04b828b6c0feefd0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_04b828b6c0feefd0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_04b828b6c0feefd0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_04b828b6c0feefd0)]
    fn rust_04b828b6c0feefd0(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_04b828b6c0feefd0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_04b828b6c0feefd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_04B828B6C0FEEFD0,
        GROUP_NAME,
        "count_rust_xblwp7_04b828b6c0feefd0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_04b828b6c0feefd0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_04b828b6c0feefd0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_04b828b6c0feefd0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_04b828b6c0feefd0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_04b828b6c0feefd0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_04b828b6c0feefd0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_04b828b6c0feefd0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_04b828b6c0feefd0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_04b828b6c0feefd0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_04b828b6c0feefd0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_04b828b6c0feefd0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_04b828b6c0feefd0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_04b828b6c0feefd0)]
    fn reference_04b828b6c0feefd0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_04b828b6c0feefd0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0e5a8c1e43a01746(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0E5A8C1E43A01746,
        GROUP_NAME,
        "count_rust_playstation_vita_0e5a8c1e43a01746"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0e5a8c1e43a01746)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0e5a8c1e43a01746)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0e5a8c1e43a01746)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0e5a8c1e43a01746)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0e5a8c1e43a01746)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0e5a8c1e43a01746)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0e5a8c1e43a01746)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0e5a8c1e43a01746)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0e5a8c1e43a01746)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0e5a8c1e43a01746)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0e5a8c1e43a01746)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0e5a8c1e43a01746)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0e5a8c1e43a01746)]
    fn rust_0e5a8c1e43a01746(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0e5a8c1e43a01746"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0e5a8c1e43a01746(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0E5A8C1E43A01746,
        GROUP_NAME,
        "count_rust_playstation_vita_0e5a8c1e43a01746"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0e5a8c1e43a01746)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0e5a8c1e43a01746)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0e5a8c1e43a01746)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0e5a8c1e43a01746)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0e5a8c1e43a01746)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0e5a8c1e43a01746)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0e5a8c1e43a01746)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0e5a8c1e43a01746)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0e5a8c1e43a01746)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0e5a8c1e43a01746)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0e5a8c1e43a01746)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0e5a8c1e43a01746)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0e5a8c1e43a01746)]
    fn reference_0e5a8c1e43a01746(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0e5a8c1e43a01746"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0e96e9f3cfa648eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0E96E9F3CFA648EB,
        GROUP_NAME,
        "count_rust_prtg_network_monitor_0e96e9f3cfa648eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0e96e9f3cfa648eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0e96e9f3cfa648eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0e96e9f3cfa648eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0e96e9f3cfa648eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0e96e9f3cfa648eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0e96e9f3cfa648eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0e96e9f3cfa648eb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0e96e9f3cfa648eb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0e96e9f3cfa648eb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0e96e9f3cfa648eb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0e96e9f3cfa648eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0e96e9f3cfa648eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0e96e9f3cfa648eb)]
    fn rust_0e96e9f3cfa648eb(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0e96e9f3cfa648eb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0e96e9f3cfa648eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0E96E9F3CFA648EB,
        GROUP_NAME,
        "count_rust_prtg_network_monitor_0e96e9f3cfa648eb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0e96e9f3cfa648eb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0e96e9f3cfa648eb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0e96e9f3cfa648eb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0e96e9f3cfa648eb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0e96e9f3cfa648eb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0e96e9f3cfa648eb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0e96e9f3cfa648eb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0e96e9f3cfa648eb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0e96e9f3cfa648eb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0e96e9f3cfa648eb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0e96e9f3cfa648eb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0e96e9f3cfa648eb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0e96e9f3cfa648eb)]
    fn reference_0e96e9f3cfa648eb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0e96e9f3cfa648eb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_22ec005eb26bb763(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_22EC005EB26BB763,
        GROUP_NAME,
        "count_rust_decentr_22ec005eb26bb763"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_22ec005eb26bb763)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_22ec005eb26bb763)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_22ec005eb26bb763)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_22ec005eb26bb763)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_22ec005eb26bb763)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_22ec005eb26bb763)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_22ec005eb26bb763)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_22ec005eb26bb763)]
    #[bench::space_run(args = (8usize), setup = setup_rust_22ec005eb26bb763)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_22ec005eb26bb763)]
    #[bench::alternating(args = (10usize), setup = setup_rust_22ec005eb26bb763)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_22ec005eb26bb763)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_22ec005eb26bb763)]
    fn rust_22ec005eb26bb763(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_22ec005eb26bb763"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_22ec005eb26bb763(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_22EC005EB26BB763,
        GROUP_NAME,
        "count_rust_decentr_22ec005eb26bb763"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_22ec005eb26bb763)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_22ec005eb26bb763)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_22ec005eb26bb763)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_22ec005eb26bb763)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_22ec005eb26bb763)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_22ec005eb26bb763)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_22ec005eb26bb763)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_22ec005eb26bb763)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_22ec005eb26bb763)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_22ec005eb26bb763)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_22ec005eb26bb763)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_22ec005eb26bb763)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_22ec005eb26bb763)]
    fn reference_22ec005eb26bb763(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_22ec005eb26bb763"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_28193412dc12fc3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_28193412DC12FC3F,
        GROUP_NAME,
        "count_rust_chromium_gost_28193412dc12fc3f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_28193412dc12fc3f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_28193412dc12fc3f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_28193412dc12fc3f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_28193412dc12fc3f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_28193412dc12fc3f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_28193412dc12fc3f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_28193412dc12fc3f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_28193412dc12fc3f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_28193412dc12fc3f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_28193412dc12fc3f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_28193412dc12fc3f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_28193412dc12fc3f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_28193412dc12fc3f)]
    fn rust_28193412dc12fc3f(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_28193412dc12fc3f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_28193412dc12fc3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_28193412DC12FC3F,
        GROUP_NAME,
        "count_rust_chromium_gost_28193412dc12fc3f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_28193412dc12fc3f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_28193412dc12fc3f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_28193412dc12fc3f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_28193412dc12fc3f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_28193412dc12fc3f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_28193412dc12fc3f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_28193412dc12fc3f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_28193412dc12fc3f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_28193412dc12fc3f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_28193412dc12fc3f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_28193412dc12fc3f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_28193412dc12fc3f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_28193412dc12fc3f)]
    fn reference_28193412dc12fc3f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_28193412dc12fc3f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3f45a2adb4f8a71e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3F45A2ADB4F8A71E,
        GROUP_NAME,
        "count_rust_nextcloud_3f45a2adb4f8a71e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3f45a2adb4f8a71e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3f45a2adb4f8a71e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3f45a2adb4f8a71e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3f45a2adb4f8a71e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3f45a2adb4f8a71e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3f45a2adb4f8a71e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3f45a2adb4f8a71e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3f45a2adb4f8a71e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3f45a2adb4f8a71e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3f45a2adb4f8a71e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3f45a2adb4f8a71e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3f45a2adb4f8a71e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3f45a2adb4f8a71e)]
    fn rust_3f45a2adb4f8a71e(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3f45a2adb4f8a71e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3f45a2adb4f8a71e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3F45A2ADB4F8A71E,
        GROUP_NAME,
        "count_rust_nextcloud_3f45a2adb4f8a71e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3f45a2adb4f8a71e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3f45a2adb4f8a71e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3f45a2adb4f8a71e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3f45a2adb4f8a71e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3f45a2adb4f8a71e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3f45a2adb4f8a71e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3f45a2adb4f8a71e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3f45a2adb4f8a71e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3f45a2adb4f8a71e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3f45a2adb4f8a71e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3f45a2adb4f8a71e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3f45a2adb4f8a71e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3f45a2adb4f8a71e)]
    fn reference_3f45a2adb4f8a71e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3f45a2adb4f8a71e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4c93b999882b0785(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4C93B999882B0785,
        GROUP_NAME,
        "count_rust_symbian_3_4c93b999882b0785"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4c93b999882b0785)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4c93b999882b0785)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4c93b999882b0785)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4c93b999882b0785)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4c93b999882b0785)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4c93b999882b0785)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4c93b999882b0785)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4c93b999882b0785)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4c93b999882b0785)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4c93b999882b0785)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4c93b999882b0785)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4c93b999882b0785)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4c93b999882b0785)]
    fn rust_4c93b999882b0785(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4c93b999882b0785"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4c93b999882b0785(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4C93B999882B0785,
        GROUP_NAME,
        "count_rust_symbian_3_4c93b999882b0785"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4c93b999882b0785)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4c93b999882b0785)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4c93b999882b0785)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4c93b999882b0785)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4c93b999882b0785)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4c93b999882b0785)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4c93b999882b0785)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4c93b999882b0785)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4c93b999882b0785)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4c93b999882b0785)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4c93b999882b0785)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4c93b999882b0785)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4c93b999882b0785)]
    fn reference_4c93b999882b0785(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4c93b999882b0785"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_68816964bb37ed20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_68816964BB37ED20,
        GROUP_NAME,
        "count_rust_espn_go_68816964bb37ed20"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_68816964bb37ed20)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_68816964bb37ed20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_68816964bb37ed20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_68816964bb37ed20)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_68816964bb37ed20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_68816964bb37ed20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_68816964bb37ed20)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_68816964bb37ed20)]
    #[bench::space_run(args = (8usize), setup = setup_rust_68816964bb37ed20)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_68816964bb37ed20)]
    #[bench::alternating(args = (10usize), setup = setup_rust_68816964bb37ed20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_68816964bb37ed20)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_68816964bb37ed20)]
    fn rust_68816964bb37ed20(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_68816964bb37ed20"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_68816964bb37ed20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_68816964BB37ED20,
        GROUP_NAME,
        "count_rust_espn_go_68816964bb37ed20"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_68816964bb37ed20)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_68816964bb37ed20)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_68816964bb37ed20)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_68816964bb37ed20)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_68816964bb37ed20)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_68816964bb37ed20)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_68816964bb37ed20)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_68816964bb37ed20)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_68816964bb37ed20)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_68816964bb37ed20)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_68816964bb37ed20)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_68816964bb37ed20)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_68816964bb37ed20)]
    fn reference_68816964bb37ed20(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_68816964bb37ed20"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8181ec993b45d2a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8181EC993B45D2A4,
        GROUP_NAME,
        "count_rust_windows_nt_5_0_8181ec993b45d2a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8181ec993b45d2a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8181ec993b45d2a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8181ec993b45d2a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8181ec993b45d2a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8181ec993b45d2a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8181ec993b45d2a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8181ec993b45d2a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8181ec993b45d2a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8181ec993b45d2a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8181ec993b45d2a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8181ec993b45d2a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8181ec993b45d2a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8181ec993b45d2a4)]
    fn rust_8181ec993b45d2a4(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8181ec993b45d2a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8181ec993b45d2a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8181EC993B45D2A4,
        GROUP_NAME,
        "count_rust_windows_nt_5_0_8181ec993b45d2a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8181ec993b45d2a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8181ec993b45d2a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8181ec993b45d2a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8181ec993b45d2a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8181ec993b45d2a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8181ec993b45d2a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8181ec993b45d2a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8181ec993b45d2a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8181ec993b45d2a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8181ec993b45d2a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8181ec993b45d2a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8181ec993b45d2a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8181ec993b45d2a4)]
    fn reference_8181ec993b45d2a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8181ec993b45d2a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_87a5b81c992cfb9c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_87A5B81C992CFB9C,
        GROUP_NAME,
        "count_rust_windows_10_87a5b81c992cfb9c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_87a5b81c992cfb9c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_87a5b81c992cfb9c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_87a5b81c992cfb9c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_87a5b81c992cfb9c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_87a5b81c992cfb9c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_87a5b81c992cfb9c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_87a5b81c992cfb9c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_87a5b81c992cfb9c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_87a5b81c992cfb9c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_87a5b81c992cfb9c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_87a5b81c992cfb9c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_87a5b81c992cfb9c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_87a5b81c992cfb9c)]
    fn rust_87a5b81c992cfb9c(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_87a5b81c992cfb9c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_87a5b81c992cfb9c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_87A5B81C992CFB9C,
        GROUP_NAME,
        "count_rust_windows_10_87a5b81c992cfb9c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_87a5b81c992cfb9c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_87a5b81c992cfb9c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_87a5b81c992cfb9c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_87a5b81c992cfb9c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_87a5b81c992cfb9c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_87a5b81c992cfb9c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_87a5b81c992cfb9c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_87a5b81c992cfb9c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_87a5b81c992cfb9c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_87a5b81c992cfb9c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_87a5b81c992cfb9c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_87a5b81c992cfb9c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_87a5b81c992cfb9c)]
    fn reference_87a5b81c992cfb9c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_87a5b81c992cfb9c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9bfe34cd3bdf05a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9BFE34CD3BDF05A6,
        GROUP_NAME,
        "count_rust_audioboom_com_9bfe34cd3bdf05a6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9bfe34cd3bdf05a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9bfe34cd3bdf05a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9bfe34cd3bdf05a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9bfe34cd3bdf05a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9bfe34cd3bdf05a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9bfe34cd3bdf05a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9bfe34cd3bdf05a6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9bfe34cd3bdf05a6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9bfe34cd3bdf05a6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9bfe34cd3bdf05a6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9bfe34cd3bdf05a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9bfe34cd3bdf05a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9bfe34cd3bdf05a6)]
    fn rust_9bfe34cd3bdf05a6(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9bfe34cd3bdf05a6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9bfe34cd3bdf05a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9BFE34CD3BDF05A6,
        GROUP_NAME,
        "count_rust_audioboom_com_9bfe34cd3bdf05a6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9bfe34cd3bdf05a6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9bfe34cd3bdf05a6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9bfe34cd3bdf05a6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9bfe34cd3bdf05a6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9bfe34cd3bdf05a6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9bfe34cd3bdf05a6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9bfe34cd3bdf05a6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9bfe34cd3bdf05a6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9bfe34cd3bdf05a6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9bfe34cd3bdf05a6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9bfe34cd3bdf05a6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9bfe34cd3bdf05a6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9bfe34cd3bdf05a6)]
    fn reference_9bfe34cd3bdf05a6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9bfe34cd3bdf05a6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9dbc9adf52bbf155(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9DBC9ADF52BBF155,
        GROUP_NAME,
        "count_rust_playstation_portable_9dbc9adf52bbf155"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9dbc9adf52bbf155)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9dbc9adf52bbf155)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9dbc9adf52bbf155)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9dbc9adf52bbf155)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9dbc9adf52bbf155)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9dbc9adf52bbf155)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9dbc9adf52bbf155)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9dbc9adf52bbf155)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9dbc9adf52bbf155)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9dbc9adf52bbf155)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9dbc9adf52bbf155)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9dbc9adf52bbf155)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9dbc9adf52bbf155)]
    fn rust_9dbc9adf52bbf155(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9dbc9adf52bbf155"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9dbc9adf52bbf155(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9DBC9ADF52BBF155,
        GROUP_NAME,
        "count_rust_playstation_portable_9dbc9adf52bbf155"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9dbc9adf52bbf155)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9dbc9adf52bbf155)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9dbc9adf52bbf155)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9dbc9adf52bbf155)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9dbc9adf52bbf155)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9dbc9adf52bbf155)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9dbc9adf52bbf155)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9dbc9adf52bbf155)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9dbc9adf52bbf155)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9dbc9adf52bbf155)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9dbc9adf52bbf155)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9dbc9adf52bbf155)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9dbc9adf52bbf155)]
    fn reference_9dbc9adf52bbf155(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9dbc9adf52bbf155"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aa295e070f8f4bcc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AA295E070F8F4BCC, GROUP_NAME, "count_rust_avant_aa295e070f8f4bcc")]
    #[bench::empty(args = (0usize), setup = setup_rust_aa295e070f8f4bcc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aa295e070f8f4bcc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aa295e070f8f4bcc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aa295e070f8f4bcc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aa295e070f8f4bcc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aa295e070f8f4bcc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aa295e070f8f4bcc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aa295e070f8f4bcc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aa295e070f8f4bcc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aa295e070f8f4bcc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aa295e070f8f4bcc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aa295e070f8f4bcc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aa295e070f8f4bcc)]
    fn rust_aa295e070f8f4bcc(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aa295e070f8f4bcc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aa295e070f8f4bcc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AA295E070F8F4BCC,
        GROUP_NAME,
        "count_rust_avant_aa295e070f8f4bcc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aa295e070f8f4bcc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aa295e070f8f4bcc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aa295e070f8f4bcc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aa295e070f8f4bcc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aa295e070f8f4bcc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aa295e070f8f4bcc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aa295e070f8f4bcc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aa295e070f8f4bcc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aa295e070f8f4bcc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aa295e070f8f4bcc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aa295e070f8f4bcc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aa295e070f8f4bcc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aa295e070f8f4bcc)]
    fn reference_aa295e070f8f4bcc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aa295e070f8f4bcc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ad60648de1c61b40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AD60648DE1C61B40,
        GROUP_NAME,
        "count_rust_qaxbrowser_ad60648de1c61b40"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ad60648de1c61b40)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ad60648de1c61b40)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ad60648de1c61b40)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ad60648de1c61b40)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ad60648de1c61b40)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ad60648de1c61b40)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ad60648de1c61b40)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ad60648de1c61b40)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ad60648de1c61b40)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ad60648de1c61b40)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ad60648de1c61b40)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ad60648de1c61b40)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ad60648de1c61b40)]
    fn rust_ad60648de1c61b40(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ad60648de1c61b40"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad60648de1c61b40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD60648DE1C61B40,
        GROUP_NAME,
        "count_rust_qaxbrowser_ad60648de1c61b40"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad60648de1c61b40)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad60648de1c61b40)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad60648de1c61b40)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad60648de1c61b40)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad60648de1c61b40)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad60648de1c61b40)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad60648de1c61b40)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad60648de1c61b40)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad60648de1c61b40)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad60648de1c61b40)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad60648de1c61b40)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad60648de1c61b40)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad60648de1c61b40)]
    fn reference_ad60648de1c61b40(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad60648de1c61b40"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b0872e4ee20c0e34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B0872E4EE20C0E34, GROUP_NAME, "count_rust_talon_b0872e4ee20c0e34")]
    #[bench::empty(args = (0usize), setup = setup_rust_b0872e4ee20c0e34)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b0872e4ee20c0e34)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b0872e4ee20c0e34)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b0872e4ee20c0e34)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b0872e4ee20c0e34)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b0872e4ee20c0e34)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b0872e4ee20c0e34)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b0872e4ee20c0e34)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b0872e4ee20c0e34)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b0872e4ee20c0e34)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b0872e4ee20c0e34)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b0872e4ee20c0e34)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b0872e4ee20c0e34)]
    fn rust_b0872e4ee20c0e34(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b0872e4ee20c0e34"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b0872e4ee20c0e34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B0872E4EE20C0E34,
        GROUP_NAME,
        "count_rust_talon_b0872e4ee20c0e34"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b0872e4ee20c0e34)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b0872e4ee20c0e34)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b0872e4ee20c0e34)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b0872e4ee20c0e34)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b0872e4ee20c0e34)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b0872e4ee20c0e34)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b0872e4ee20c0e34)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b0872e4ee20c0e34)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b0872e4ee20c0e34)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b0872e4ee20c0e34)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b0872e4ee20c0e34)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b0872e4ee20c0e34)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b0872e4ee20c0e34)]
    fn reference_b0872e4ee20c0e34(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b0872e4ee20c0e34"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b0f64b589c5209c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B0F64B589C5209C6,
        GROUP_NAME,
        "count_rust_windows_nt_10_0_b0f64b589c5209c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b0f64b589c5209c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b0f64b589c5209c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b0f64b589c5209c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b0f64b589c5209c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b0f64b589c5209c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b0f64b589c5209c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b0f64b589c5209c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b0f64b589c5209c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b0f64b589c5209c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b0f64b589c5209c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b0f64b589c5209c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b0f64b589c5209c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b0f64b589c5209c6)]
    fn rust_b0f64b589c5209c6(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b0f64b589c5209c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b0f64b589c5209c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B0F64B589C5209C6,
        GROUP_NAME,
        "count_rust_windows_nt_10_0_b0f64b589c5209c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b0f64b589c5209c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b0f64b589c5209c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b0f64b589c5209c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b0f64b589c5209c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b0f64b589c5209c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b0f64b589c5209c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b0f64b589c5209c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b0f64b589c5209c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b0f64b589c5209c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b0f64b589c5209c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b0f64b589c5209c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b0f64b589c5209c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b0f64b589c5209c6)]
    fn reference_b0f64b589c5209c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b0f64b589c5209c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b391ba505cfea0f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B391BA505CFEA0F4,
        GROUP_NAME,
        "count_rust_dreamcast_b391ba505cfea0f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b391ba505cfea0f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b391ba505cfea0f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b391ba505cfea0f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b391ba505cfea0f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b391ba505cfea0f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b391ba505cfea0f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b391ba505cfea0f4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b391ba505cfea0f4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b391ba505cfea0f4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b391ba505cfea0f4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b391ba505cfea0f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b391ba505cfea0f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b391ba505cfea0f4)]
    fn rust_b391ba505cfea0f4(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b391ba505cfea0f4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b391ba505cfea0f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B391BA505CFEA0F4,
        GROUP_NAME,
        "count_rust_dreamcast_b391ba505cfea0f4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b391ba505cfea0f4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b391ba505cfea0f4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b391ba505cfea0f4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b391ba505cfea0f4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b391ba505cfea0f4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b391ba505cfea0f4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b391ba505cfea0f4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b391ba505cfea0f4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b391ba505cfea0f4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b391ba505cfea0f4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b391ba505cfea0f4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b391ba505cfea0f4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b391ba505cfea0f4)]
    fn reference_b391ba505cfea0f4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b391ba505cfea0f4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b65fbf17c54a1d6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B65FBF17C54A1D6D,
        GROUP_NAME,
        "count_rust_googletv_b65fbf17c54a1d6d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b65fbf17c54a1d6d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b65fbf17c54a1d6d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b65fbf17c54a1d6d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b65fbf17c54a1d6d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b65fbf17c54a1d6d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b65fbf17c54a1d6d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b65fbf17c54a1d6d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b65fbf17c54a1d6d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b65fbf17c54a1d6d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b65fbf17c54a1d6d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b65fbf17c54a1d6d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b65fbf17c54a1d6d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b65fbf17c54a1d6d)]
    fn rust_b65fbf17c54a1d6d(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b65fbf17c54a1d6d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b65fbf17c54a1d6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B65FBF17C54A1D6D,
        GROUP_NAME,
        "count_rust_googletv_b65fbf17c54a1d6d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b65fbf17c54a1d6d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b65fbf17c54a1d6d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b65fbf17c54a1d6d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b65fbf17c54a1d6d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b65fbf17c54a1d6d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b65fbf17c54a1d6d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b65fbf17c54a1d6d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b65fbf17c54a1d6d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b65fbf17c54a1d6d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b65fbf17c54a1d6d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b65fbf17c54a1d6d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b65fbf17c54a1d6d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b65fbf17c54a1d6d)]
    fn reference_b65fbf17c54a1d6d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b65fbf17c54a1d6d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b85094eef5bf3b34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B85094EEF5BF3B34,
        GROUP_NAME,
        "count_rust_sparrow_b85094eef5bf3b34"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b85094eef5bf3b34)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b85094eef5bf3b34)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b85094eef5bf3b34)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b85094eef5bf3b34)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b85094eef5bf3b34)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b85094eef5bf3b34)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b85094eef5bf3b34)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b85094eef5bf3b34)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b85094eef5bf3b34)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b85094eef5bf3b34)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b85094eef5bf3b34)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b85094eef5bf3b34)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b85094eef5bf3b34)]
    fn rust_b85094eef5bf3b34(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b85094eef5bf3b34"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b85094eef5bf3b34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B85094EEF5BF3B34,
        GROUP_NAME,
        "count_rust_sparrow_b85094eef5bf3b34"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b85094eef5bf3b34)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b85094eef5bf3b34)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b85094eef5bf3b34)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b85094eef5bf3b34)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b85094eef5bf3b34)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b85094eef5bf3b34)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b85094eef5bf3b34)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b85094eef5bf3b34)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b85094eef5bf3b34)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b85094eef5bf3b34)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b85094eef5bf3b34)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b85094eef5bf3b34)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b85094eef5bf3b34)]
    fn reference_b85094eef5bf3b34(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b85094eef5bf3b34"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c90d0ba1ffc0a8e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C90D0BA1FFC0A8E6,
        GROUP_NAME,
        "count_rust_windows_nt_6_3_c90d0ba1ffc0a8e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c90d0ba1ffc0a8e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c90d0ba1ffc0a8e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c90d0ba1ffc0a8e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c90d0ba1ffc0a8e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c90d0ba1ffc0a8e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c90d0ba1ffc0a8e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c90d0ba1ffc0a8e6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c90d0ba1ffc0a8e6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c90d0ba1ffc0a8e6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c90d0ba1ffc0a8e6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c90d0ba1ffc0a8e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c90d0ba1ffc0a8e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c90d0ba1ffc0a8e6)]
    fn rust_c90d0ba1ffc0a8e6(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c90d0ba1ffc0a8e6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c90d0ba1ffc0a8e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C90D0BA1FFC0A8E6,
        GROUP_NAME,
        "count_rust_windows_nt_6_3_c90d0ba1ffc0a8e6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c90d0ba1ffc0a8e6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c90d0ba1ffc0a8e6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c90d0ba1ffc0a8e6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c90d0ba1ffc0a8e6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c90d0ba1ffc0a8e6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c90d0ba1ffc0a8e6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c90d0ba1ffc0a8e6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c90d0ba1ffc0a8e6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c90d0ba1ffc0a8e6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c90d0ba1ffc0a8e6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c90d0ba1ffc0a8e6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c90d0ba1ffc0a8e6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c90d0ba1ffc0a8e6)]
    fn reference_c90d0ba1ffc0a8e6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c90d0ba1ffc0a8e6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cb93d4004405e253(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CB93D4004405E253,
        GROUP_NAME,
        "count_rust_windows_nt_6_2_cb93d4004405e253"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cb93d4004405e253)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cb93d4004405e253)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cb93d4004405e253)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cb93d4004405e253)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cb93d4004405e253)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cb93d4004405e253)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cb93d4004405e253)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cb93d4004405e253)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cb93d4004405e253)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cb93d4004405e253)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cb93d4004405e253)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cb93d4004405e253)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cb93d4004405e253)]
    fn rust_cb93d4004405e253(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cb93d4004405e253"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cb93d4004405e253(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CB93D4004405E253,
        GROUP_NAME,
        "count_rust_windows_nt_6_2_cb93d4004405e253"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cb93d4004405e253)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cb93d4004405e253)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cb93d4004405e253)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cb93d4004405e253)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cb93d4004405e253)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cb93d4004405e253)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cb93d4004405e253)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cb93d4004405e253)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cb93d4004405e253)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cb93d4004405e253)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cb93d4004405e253)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cb93d4004405e253)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cb93d4004405e253)]
    fn reference_cb93d4004405e253(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cb93d4004405e253"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cbb08155b2f6a997(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CBB08155B2F6A997,
        GROUP_NAME,
        "count_rust_qtcarbrowser_cbb08155b2f6a997"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cbb08155b2f6a997)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cbb08155b2f6a997)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cbb08155b2f6a997)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cbb08155b2f6a997)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cbb08155b2f6a997)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cbb08155b2f6a997)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cbb08155b2f6a997)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cbb08155b2f6a997)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cbb08155b2f6a997)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cbb08155b2f6a997)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cbb08155b2f6a997)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cbb08155b2f6a997)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cbb08155b2f6a997)]
    fn rust_cbb08155b2f6a997(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cbb08155b2f6a997"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cbb08155b2f6a997(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CBB08155B2F6A997,
        GROUP_NAME,
        "count_rust_qtcarbrowser_cbb08155b2f6a997"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cbb08155b2f6a997)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cbb08155b2f6a997)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cbb08155b2f6a997)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cbb08155b2f6a997)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cbb08155b2f6a997)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cbb08155b2f6a997)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cbb08155b2f6a997)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cbb08155b2f6a997)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cbb08155b2f6a997)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cbb08155b2f6a997)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cbb08155b2f6a997)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cbb08155b2f6a997)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cbb08155b2f6a997)]
    fn reference_cbb08155b2f6a997(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cbb08155b2f6a997"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc551e27ca3e4a69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CC551E27CA3E4A69,
        GROUP_NAME,
        "count_rust_statuscake_cc551e27ca3e4a69"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cc551e27ca3e4a69)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc551e27ca3e4a69)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc551e27ca3e4a69)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc551e27ca3e4a69)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc551e27ca3e4a69)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc551e27ca3e4a69)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc551e27ca3e4a69)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc551e27ca3e4a69)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc551e27ca3e4a69)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc551e27ca3e4a69)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc551e27ca3e4a69)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc551e27ca3e4a69)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc551e27ca3e4a69)]
    fn rust_cc551e27ca3e4a69(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc551e27ca3e4a69"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc551e27ca3e4a69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC551E27CA3E4A69,
        GROUP_NAME,
        "count_rust_statuscake_cc551e27ca3e4a69"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc551e27ca3e4a69)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc551e27ca3e4a69)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc551e27ca3e4a69)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc551e27ca3e4a69)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc551e27ca3e4a69)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc551e27ca3e4a69)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc551e27ca3e4a69)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc551e27ca3e4a69)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc551e27ca3e4a69)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc551e27ca3e4a69)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc551e27ca3e4a69)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc551e27ca3e4a69)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc551e27ca3e4a69)]
    fn reference_cc551e27ca3e4a69(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc551e27ca3e4a69"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cdf6f627dae74cd9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CDF6F627DAE74CD9, GROUP_NAME, "count_rust_meego_cdf6f627dae74cd9")]
    #[bench::empty(args = (0usize), setup = setup_rust_cdf6f627dae74cd9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cdf6f627dae74cd9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cdf6f627dae74cd9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cdf6f627dae74cd9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cdf6f627dae74cd9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cdf6f627dae74cd9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cdf6f627dae74cd9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cdf6f627dae74cd9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cdf6f627dae74cd9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cdf6f627dae74cd9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cdf6f627dae74cd9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cdf6f627dae74cd9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cdf6f627dae74cd9)]
    fn rust_cdf6f627dae74cd9(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cdf6f627dae74cd9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cdf6f627dae74cd9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CDF6F627DAE74CD9,
        GROUP_NAME,
        "count_rust_meego_cdf6f627dae74cd9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cdf6f627dae74cd9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cdf6f627dae74cd9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cdf6f627dae74cd9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cdf6f627dae74cd9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cdf6f627dae74cd9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cdf6f627dae74cd9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cdf6f627dae74cd9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cdf6f627dae74cd9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cdf6f627dae74cd9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cdf6f627dae74cd9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cdf6f627dae74cd9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cdf6f627dae74cd9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cdf6f627dae74cd9)]
    fn reference_cdf6f627dae74cd9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cdf6f627dae74cd9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ce399f12df4f45cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CE399F12DF4F45CD,
        GROUP_NAME,
        "count_rust_nintendo_3ds_ce399f12df4f45cd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ce399f12df4f45cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ce399f12df4f45cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ce399f12df4f45cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ce399f12df4f45cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ce399f12df4f45cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ce399f12df4f45cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ce399f12df4f45cd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ce399f12df4f45cd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ce399f12df4f45cd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ce399f12df4f45cd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ce399f12df4f45cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ce399f12df4f45cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ce399f12df4f45cd)]
    fn rust_ce399f12df4f45cd(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ce399f12df4f45cd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ce399f12df4f45cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CE399F12DF4F45CD,
        GROUP_NAME,
        "count_rust_nintendo_3ds_ce399f12df4f45cd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ce399f12df4f45cd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ce399f12df4f45cd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ce399f12df4f45cd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ce399f12df4f45cd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ce399f12df4f45cd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ce399f12df4f45cd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ce399f12df4f45cd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ce399f12df4f45cd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ce399f12df4f45cd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ce399f12df4f45cd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ce399f12df4f45cd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ce399f12df4f45cd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ce399f12df4f45cd)]
    fn reference_ce399f12df4f45cd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ce399f12df4f45cd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d436930fbe4db132(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D436930FBE4DB132,
        GROUP_NAME,
        "count_rust_win_9x_4_90_d436930fbe4db132"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d436930fbe4db132)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d436930fbe4db132)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d436930fbe4db132)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d436930fbe4db132)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d436930fbe4db132)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d436930fbe4db132)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d436930fbe4db132)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d436930fbe4db132)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d436930fbe4db132)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d436930fbe4db132)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d436930fbe4db132)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d436930fbe4db132)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d436930fbe4db132)]
    fn rust_d436930fbe4db132(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d436930fbe4db132"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d436930fbe4db132(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D436930FBE4DB132,
        GROUP_NAME,
        "count_rust_win_9x_4_90_d436930fbe4db132"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d436930fbe4db132)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d436930fbe4db132)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d436930fbe4db132)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d436930fbe4db132)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d436930fbe4db132)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d436930fbe4db132)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d436930fbe4db132)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d436930fbe4db132)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d436930fbe4db132)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d436930fbe4db132)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d436930fbe4db132)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d436930fbe4db132)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d436930fbe4db132)]
    fn reference_d436930fbe4db132(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d436930fbe4db132"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d486e55a83468c8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D486E55A83468C8F,
        GROUP_NAME,
        "count_rust_i_inst_archlib_d486e55a83468c8f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d486e55a83468c8f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d486e55a83468c8f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d486e55a83468c8f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d486e55a83468c8f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d486e55a83468c8f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d486e55a83468c8f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d486e55a83468c8f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d486e55a83468c8f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d486e55a83468c8f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d486e55a83468c8f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d486e55a83468c8f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d486e55a83468c8f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d486e55a83468c8f)]
    fn rust_d486e55a83468c8f(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d486e55a83468c8f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d486e55a83468c8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D486E55A83468C8F,
        GROUP_NAME,
        "count_rust_i_inst_archlib_d486e55a83468c8f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d486e55a83468c8f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d486e55a83468c8f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d486e55a83468c8f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d486e55a83468c8f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d486e55a83468c8f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d486e55a83468c8f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d486e55a83468c8f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d486e55a83468c8f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d486e55a83468c8f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d486e55a83468c8f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d486e55a83468c8f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d486e55a83468c8f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d486e55a83468c8f)]
    fn reference_d486e55a83468c8f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d486e55a83468c8f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d7438568d0275861(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D7438568D0275861,
        GROUP_NAME,
        "count_rust_i_inst_lib_d7438568d0275861"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d7438568d0275861)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d7438568d0275861)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d7438568d0275861)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d7438568d0275861)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d7438568d0275861)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d7438568d0275861)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d7438568d0275861)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d7438568d0275861)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d7438568d0275861)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d7438568d0275861)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d7438568d0275861)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d7438568d0275861)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d7438568d0275861)]
    fn rust_d7438568d0275861(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d7438568d0275861"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d7438568d0275861(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D7438568D0275861,
        GROUP_NAME,
        "count_rust_i_inst_lib_d7438568d0275861"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d7438568d0275861)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d7438568d0275861)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d7438568d0275861)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d7438568d0275861)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d7438568d0275861)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d7438568d0275861)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d7438568d0275861)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d7438568d0275861)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d7438568d0275861)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d7438568d0275861)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d7438568d0275861)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d7438568d0275861)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d7438568d0275861)]
    fn reference_d7438568d0275861(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d7438568d0275861"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dadf03fde6d733f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DADF03FDE6D733F1,
        GROUP_NAME,
        "count_rust_s3gof3r_dadf03fde6d733f1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dadf03fde6d733f1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dadf03fde6d733f1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dadf03fde6d733f1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dadf03fde6d733f1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dadf03fde6d733f1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dadf03fde6d733f1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dadf03fde6d733f1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dadf03fde6d733f1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dadf03fde6d733f1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dadf03fde6d733f1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dadf03fde6d733f1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dadf03fde6d733f1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dadf03fde6d733f1)]
    fn rust_dadf03fde6d733f1(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dadf03fde6d733f1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dadf03fde6d733f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DADF03FDE6D733F1,
        GROUP_NAME,
        "count_rust_s3gof3r_dadf03fde6d733f1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dadf03fde6d733f1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dadf03fde6d733f1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dadf03fde6d733f1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dadf03fde6d733f1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dadf03fde6d733f1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dadf03fde6d733f1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dadf03fde6d733f1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dadf03fde6d733f1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dadf03fde6d733f1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dadf03fde6d733f1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dadf03fde6d733f1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dadf03fde6d733f1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dadf03fde6d733f1)]
    fn reference_dadf03fde6d733f1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dadf03fde6d733f1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e2a396ac48766f72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E2A396AC48766F72,
        GROUP_NAME,
        "count_rust_espnradio_com_e2a396ac48766f72"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e2a396ac48766f72)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e2a396ac48766f72)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e2a396ac48766f72)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e2a396ac48766f72)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e2a396ac48766f72)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e2a396ac48766f72)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e2a396ac48766f72)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e2a396ac48766f72)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e2a396ac48766f72)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e2a396ac48766f72)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e2a396ac48766f72)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e2a396ac48766f72)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e2a396ac48766f72)]
    fn rust_e2a396ac48766f72(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e2a396ac48766f72"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e2a396ac48766f72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E2A396AC48766F72,
        GROUP_NAME,
        "count_rust_espnradio_com_e2a396ac48766f72"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e2a396ac48766f72)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e2a396ac48766f72)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e2a396ac48766f72)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e2a396ac48766f72)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e2a396ac48766f72)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e2a396ac48766f72)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e2a396ac48766f72)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e2a396ac48766f72)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e2a396ac48766f72)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e2a396ac48766f72)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e2a396ac48766f72)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e2a396ac48766f72)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e2a396ac48766f72)]
    fn reference_e2a396ac48766f72(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e2a396ac48766f72"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e552253236b16aea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E552253236B16AEA,
        GROUP_NAME,
        "count_rust_teleca_e552253236b16aea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e552253236b16aea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e552253236b16aea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e552253236b16aea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e552253236b16aea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e552253236b16aea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e552253236b16aea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e552253236b16aea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e552253236b16aea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e552253236b16aea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e552253236b16aea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e552253236b16aea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e552253236b16aea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e552253236b16aea)]
    fn rust_e552253236b16aea(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e552253236b16aea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e552253236b16aea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E552253236B16AEA,
        GROUP_NAME,
        "count_rust_teleca_e552253236b16aea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e552253236b16aea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e552253236b16aea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e552253236b16aea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e552253236b16aea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e552253236b16aea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e552253236b16aea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e552253236b16aea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e552253236b16aea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e552253236b16aea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e552253236b16aea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e552253236b16aea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e552253236b16aea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e552253236b16aea)]
    fn reference_e552253236b16aea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e552253236b16aea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e6f4982aaa0c9ff2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E6F4982AAA0C9FF2,
        GROUP_NAME,
        "count_rust_download_master_e6f4982aaa0c9ff2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e6f4982aaa0c9ff2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e6f4982aaa0c9ff2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e6f4982aaa0c9ff2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e6f4982aaa0c9ff2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e6f4982aaa0c9ff2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e6f4982aaa0c9ff2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e6f4982aaa0c9ff2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e6f4982aaa0c9ff2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e6f4982aaa0c9ff2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e6f4982aaa0c9ff2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e6f4982aaa0c9ff2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e6f4982aaa0c9ff2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e6f4982aaa0c9ff2)]
    fn rust_e6f4982aaa0c9ff2(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e6f4982aaa0c9ff2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e6f4982aaa0c9ff2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E6F4982AAA0C9FF2,
        GROUP_NAME,
        "count_rust_download_master_e6f4982aaa0c9ff2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e6f4982aaa0c9ff2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e6f4982aaa0c9ff2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e6f4982aaa0c9ff2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e6f4982aaa0c9ff2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e6f4982aaa0c9ff2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e6f4982aaa0c9ff2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e6f4982aaa0c9ff2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e6f4982aaa0c9ff2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e6f4982aaa0c9ff2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e6f4982aaa0c9ff2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e6f4982aaa0c9ff2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e6f4982aaa0c9ff2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e6f4982aaa0c9ff2)]
    fn reference_e6f4982aaa0c9ff2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e6f4982aaa0c9ff2"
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
                criterion::BenchmarkId::new(RUST_04B828B6C0FEEFD0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_04b828b6c0feefd0(regime);
                    bencher.iter(|| rust_04b828b6c0feefd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_04B828B6C0FEEFD0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_04b828b6c0feefd0(regime);
                    bencher.iter(|| reference_04b828b6c0feefd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0E5A8C1E43A01746.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0e5a8c1e43a01746(regime);
                    bencher.iter(|| rust_0e5a8c1e43a01746(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0E5A8C1E43A01746.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0e5a8c1e43a01746(regime);
                    bencher.iter(|| reference_0e5a8c1e43a01746(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0E96E9F3CFA648EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0e96e9f3cfa648eb(regime);
                    bencher.iter(|| rust_0e96e9f3cfa648eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0E96E9F3CFA648EB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0e96e9f3cfa648eb(regime);
                    bencher.iter(|| reference_0e96e9f3cfa648eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_22EC005EB26BB763.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_22ec005eb26bb763(regime);
                    bencher.iter(|| rust_22ec005eb26bb763(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_22EC005EB26BB763.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_22ec005eb26bb763(regime);
                    bencher.iter(|| reference_22ec005eb26bb763(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_28193412DC12FC3F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_28193412dc12fc3f(regime);
                    bencher.iter(|| rust_28193412dc12fc3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_28193412DC12FC3F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_28193412dc12fc3f(regime);
                    bencher.iter(|| reference_28193412dc12fc3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3F45A2ADB4F8A71E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3f45a2adb4f8a71e(regime);
                    bencher.iter(|| rust_3f45a2adb4f8a71e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3F45A2ADB4F8A71E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3f45a2adb4f8a71e(regime);
                    bencher.iter(|| reference_3f45a2adb4f8a71e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4C93B999882B0785.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4c93b999882b0785(regime);
                    bencher.iter(|| rust_4c93b999882b0785(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4C93B999882B0785.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4c93b999882b0785(regime);
                    bencher.iter(|| reference_4c93b999882b0785(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_68816964BB37ED20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_68816964bb37ed20(regime);
                    bencher.iter(|| rust_68816964bb37ed20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_68816964BB37ED20.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_68816964bb37ed20(regime);
                    bencher.iter(|| reference_68816964bb37ed20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8181EC993B45D2A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8181ec993b45d2a4(regime);
                    bencher.iter(|| rust_8181ec993b45d2a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8181EC993B45D2A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8181ec993b45d2a4(regime);
                    bencher.iter(|| reference_8181ec993b45d2a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_87A5B81C992CFB9C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_87a5b81c992cfb9c(regime);
                    bencher.iter(|| rust_87a5b81c992cfb9c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_87A5B81C992CFB9C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_87a5b81c992cfb9c(regime);
                    bencher.iter(|| reference_87a5b81c992cfb9c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9BFE34CD3BDF05A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9bfe34cd3bdf05a6(regime);
                    bencher.iter(|| rust_9bfe34cd3bdf05a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9BFE34CD3BDF05A6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9bfe34cd3bdf05a6(regime);
                    bencher.iter(|| reference_9bfe34cd3bdf05a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9DBC9ADF52BBF155.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9dbc9adf52bbf155(regime);
                    bencher.iter(|| rust_9dbc9adf52bbf155(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9DBC9ADF52BBF155.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9dbc9adf52bbf155(regime);
                    bencher.iter(|| reference_9dbc9adf52bbf155(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AA295E070F8F4BCC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aa295e070f8f4bcc(regime);
                    bencher.iter(|| rust_aa295e070f8f4bcc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AA295E070F8F4BCC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aa295e070f8f4bcc(regime);
                    bencher.iter(|| reference_aa295e070f8f4bcc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AD60648DE1C61B40.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ad60648de1c61b40(regime);
                    bencher.iter(|| rust_ad60648de1c61b40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD60648DE1C61B40.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad60648de1c61b40(regime);
                    bencher.iter(|| reference_ad60648de1c61b40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B0872E4EE20C0E34.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b0872e4ee20c0e34(regime);
                    bencher.iter(|| rust_b0872e4ee20c0e34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B0872E4EE20C0E34.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b0872e4ee20c0e34(regime);
                    bencher.iter(|| reference_b0872e4ee20c0e34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B0F64B589C5209C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b0f64b589c5209c6(regime);
                    bencher.iter(|| rust_b0f64b589c5209c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B0F64B589C5209C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b0f64b589c5209c6(regime);
                    bencher.iter(|| reference_b0f64b589c5209c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B391BA505CFEA0F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b391ba505cfea0f4(regime);
                    bencher.iter(|| rust_b391ba505cfea0f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B391BA505CFEA0F4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b391ba505cfea0f4(regime);
                    bencher.iter(|| reference_b391ba505cfea0f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B65FBF17C54A1D6D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b65fbf17c54a1d6d(regime);
                    bencher.iter(|| rust_b65fbf17c54a1d6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B65FBF17C54A1D6D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b65fbf17c54a1d6d(regime);
                    bencher.iter(|| reference_b65fbf17c54a1d6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B85094EEF5BF3B34.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b85094eef5bf3b34(regime);
                    bencher.iter(|| rust_b85094eef5bf3b34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B85094EEF5BF3B34.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b85094eef5bf3b34(regime);
                    bencher.iter(|| reference_b85094eef5bf3b34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C90D0BA1FFC0A8E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c90d0ba1ffc0a8e6(regime);
                    bencher.iter(|| rust_c90d0ba1ffc0a8e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C90D0BA1FFC0A8E6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c90d0ba1ffc0a8e6(regime);
                    bencher.iter(|| reference_c90d0ba1ffc0a8e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CB93D4004405E253.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cb93d4004405e253(regime);
                    bencher.iter(|| rust_cb93d4004405e253(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CB93D4004405E253.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cb93d4004405e253(regime);
                    bencher.iter(|| reference_cb93d4004405e253(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CBB08155B2F6A997.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cbb08155b2f6a997(regime);
                    bencher.iter(|| rust_cbb08155b2f6a997(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CBB08155B2F6A997.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cbb08155b2f6a997(regime);
                    bencher.iter(|| reference_cbb08155b2f6a997(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC551E27CA3E4A69.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc551e27ca3e4a69(regime);
                    bencher.iter(|| rust_cc551e27ca3e4a69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC551E27CA3E4A69.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc551e27ca3e4a69(regime);
                    bencher.iter(|| reference_cc551e27ca3e4a69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CDF6F627DAE74CD9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cdf6f627dae74cd9(regime);
                    bencher.iter(|| rust_cdf6f627dae74cd9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CDF6F627DAE74CD9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cdf6f627dae74cd9(regime);
                    bencher.iter(|| reference_cdf6f627dae74cd9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CE399F12DF4F45CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ce399f12df4f45cd(regime);
                    bencher.iter(|| rust_ce399f12df4f45cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CE399F12DF4F45CD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ce399f12df4f45cd(regime);
                    bencher.iter(|| reference_ce399f12df4f45cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D436930FBE4DB132.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d436930fbe4db132(regime);
                    bencher.iter(|| rust_d436930fbe4db132(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D436930FBE4DB132.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d436930fbe4db132(regime);
                    bencher.iter(|| reference_d436930fbe4db132(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D486E55A83468C8F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d486e55a83468c8f(regime);
                    bencher.iter(|| rust_d486e55a83468c8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D486E55A83468C8F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d486e55a83468c8f(regime);
                    bencher.iter(|| reference_d486e55a83468c8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D7438568D0275861.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d7438568d0275861(regime);
                    bencher.iter(|| rust_d7438568d0275861(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D7438568D0275861.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d7438568d0275861(regime);
                    bencher.iter(|| reference_d7438568d0275861(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DADF03FDE6D733F1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dadf03fde6d733f1(regime);
                    bencher.iter(|| rust_dadf03fde6d733f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DADF03FDE6D733F1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dadf03fde6d733f1(regime);
                    bencher.iter(|| reference_dadf03fde6d733f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E2A396AC48766F72.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e2a396ac48766f72(regime);
                    bencher.iter(|| rust_e2a396ac48766f72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E2A396AC48766F72.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e2a396ac48766f72(regime);
                    bencher.iter(|| reference_e2a396ac48766f72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E552253236B16AEA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e552253236b16aea(regime);
                    bencher.iter(|| rust_e552253236b16aea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E552253236B16AEA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e552253236b16aea(regime);
                    bencher.iter(|| reference_e552253236b16aea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E6F4982AAA0C9FF2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e6f4982aaa0c9ff2(regime);
                    bencher.iter(|| rust_e6f4982aaa0c9ff2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E6F4982AAA0C9FF2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e6f4982aaa0c9ff2(regime);
                    bencher.iter(|| reference_e6f4982aaa0c9ff2(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_04B828B6C0FEEFD0 , REFERENCE_04B828B6C0FEEFD0 , RUST_0E5A8C1E43A01746 , REFERENCE_0E5A8C1E43A01746 , RUST_0E96E9F3CFA648EB , REFERENCE_0E96E9F3CFA648EB , RUST_22EC005EB26BB763 , REFERENCE_22EC005EB26BB763 , RUST_28193412DC12FC3F , REFERENCE_28193412DC12FC3F , RUST_3F45A2ADB4F8A71E , REFERENCE_3F45A2ADB4F8A71E , RUST_4C93B999882B0785 , REFERENCE_4C93B999882B0785 , RUST_68816964BB37ED20 , REFERENCE_68816964BB37ED20 , RUST_8181EC993B45D2A4 , REFERENCE_8181EC993B45D2A4 , RUST_87A5B81C992CFB9C , REFERENCE_87A5B81C992CFB9C , RUST_9BFE34CD3BDF05A6 , REFERENCE_9BFE34CD3BDF05A6 , RUST_9DBC9ADF52BBF155 , REFERENCE_9DBC9ADF52BBF155 , RUST_AA295E070F8F4BCC , REFERENCE_AA295E070F8F4BCC , RUST_AD60648DE1C61B40 , REFERENCE_AD60648DE1C61B40 , RUST_B0872E4EE20C0E34 , REFERENCE_B0872E4EE20C0E34 , RUST_B0F64B589C5209C6 , REFERENCE_B0F64B589C5209C6 , RUST_B391BA505CFEA0F4 , REFERENCE_B391BA505CFEA0F4 , RUST_B65FBF17C54A1D6D , REFERENCE_B65FBF17C54A1D6D , RUST_B85094EEF5BF3B34 , REFERENCE_B85094EEF5BF3B34 , RUST_C90D0BA1FFC0A8E6 , REFERENCE_C90D0BA1FFC0A8E6 , RUST_CB93D4004405E253 , REFERENCE_CB93D4004405E253 , RUST_CBB08155B2F6A997 , REFERENCE_CBB08155B2F6A997 , RUST_CC551E27CA3E4A69 , REFERENCE_CC551E27CA3E4A69 , RUST_CDF6F627DAE74CD9 , REFERENCE_CDF6F627DAE74CD9 , RUST_CE399F12DF4F45CD , REFERENCE_CE399F12DF4F45CD , RUST_D436930FBE4DB132 , REFERENCE_D436930FBE4DB132 , RUST_D486E55A83468C8F , REFERENCE_D486E55A83468C8F , RUST_D7438568D0275861 , REFERENCE_D7438568D0275861 , RUST_DADF03FDE6D733F1 , REFERENCE_DADF03FDE6D733F1 , RUST_E2A396AC48766F72 , REFERENCE_E2A396AC48766F72 , RUST_E552253236B16AEA , REFERENCE_E552253236B16AEA , RUST_E6F4982AAA0C9FF2 , REFERENCE_E6F4982AAA0C9FF2] , } , } ,);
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
